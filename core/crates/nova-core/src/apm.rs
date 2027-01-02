//! L'APM nel demone: porta un progetto dall'inizio alla fine (D402).
//!
//! L'ottavo passo dell'azienda dei Dot (D395, `docs/dots.md`). Deciso con
//! Gio il 10 ottobre, sulla bozza: l'APM lavora **a regole fisse**, e il
//! cervello grande serve ai controlli e al resoconto.
//!
//! 1. **Nasce**: Nova, su richiesta dell'utente, gli passa un progetto
//!    (`dot.progetto`). Uno alla volta: un altro aspetta in coda.
//! 2. **Il piano**: lo chiede all'Architetto (D400).
//! 3. **Il legale all'inizio**, sul piano.
//! 4. **La squadra**: per ogni ruolo «assumi» del piano chiede ad AR
//!    (D397), che riprende o assume, col cervello. I reparti ci sono gia'.
//! 5. **Il via**: scrive a Nova piano, squadra, tetto, dubbi del legale e
//!    domande dell'Architetto, e aspetta che l'utente lo dia (`dot.via`).
//! 6. **Il lavoro**: fase dopo fase, affida ogni compito appena quelli da
//!    cui dipende sono fatti. Il capo giudica ogni consegna (D401).
//! 7. **La fase**: chiusi i compiti, la revisione la guarda contro il suo
//!    «fatta quando», e poi il legale. Non fatta: l'Architetto la rivede, al
//!    piu' due volte; poi decide l'utente.
//! 8. **Il rilascio**: il legale guarda tutto, e Nova riceve il resoconto.
//!
//! **Il tetto**: contano solo i cervelli a consumo, come per il tetto della
//! sessione: ogni turno a consumo costa la stima di una delega
//! (`costo_stimato_delega`). Al 90% l'APM si ferma e chiede.
//!
//! **Si ferma** quando lo ferma l'utente (`dot.ferma_progetto`), quando il
//! tetto sta per finire, e quando qualcosa va deciso da lui: il legale ha
//! dei dubbi, un controllo non si e' potuto fare, una fase non va. Riparte
//! con `dot.via`. Ogni passo sta in `progetti/<nome>/progetto.jsonl`, e il
//! demone che si riaccende riprende da li'.
//!
//! **Il cambio** (D403, `dot.cambia_progetto`): l'APM non affida altro,
//! lascia finire i compiti in corso, e chiede all'Architetto il piano nuovo
//! dalla fase di adesso; i compiti fatti e uguali restano. Riparte da solo
//! se il tetto basta, se no si ferma e chiede il via. In chat scrive solo
//! quando c'e' da decidere e quando ha finito; a fine progetto, con la voce
//! accesa, lo dice.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use nova_decisioni::Decisione;
use nova_dot as d;
use nova_dot::piano;
use nova_dot::progetto::{self as pr, DoveSta, Evento, Progetto};
use nova_dot::struttura as st;
use serde_json::{json, Value};

use crate::server::Server;

/// Ogni quanto l'APM riguarda il progetto anche se nessuno lo sveglia.
const RIGUARDA: std::time::Duration = std::time::Duration::from_secs(3);

/// Quanti gettoni hanno il legale e la revisione: poche righe. Il
/// resoconto ne ha di piu'.
const GETTONI_CONTROLLO: u32 = 400;
const GETTONI_RESOCONTO: u32 = 1_500;

fn adesso() -> String {
    crate::decisioni::adesso()
}

/// La cartella di un progetto (D407): `Documenti\Dots_Project\<nome>`, o
/// quella indicata da chi l'ha chiesto.
fn cartella(nome: &str) -> PathBuf {
    crate::progetti::radice(nome)
}

/// Il progetto com'e' adesso, se c'e'.
pub fn leggi(nome: &str) -> Option<Progetto> {
    Progetto::da(nome, &pr::leggi(&cartella(nome)))
}

/// Il piano su cui lavora un progetto, e il suo file.
fn piano_di(p: &Progetto) -> Option<(piano::Piano, String)> {
    piano_versione(&p.nome, p.versione)
}

/// Una versione del piano di un progetto, e il suo file.
fn piano_versione(nome: &str, versione: u32) -> Option<(piano::Piano, String)> {
    if versione == 0 {
        return None;
    }
    let f = piano::file(&piano::cartella_del_progetto(&cartella(nome)), versione);
    let t = std::fs::read_to_string(&f).ok()?;
    let (pi, _) = piano::leggi(&t, versione).ok()?;
    Some((pi, f.display().to_string()))
}

/// Il piano nuovo e' pronto: i compiti fatti, da `da_fase` in poi, che non
/// si rifanno. Sempre quelli che l'Architetto segna «(fatto)» (D431); se il
/// piano l'ha cambiato l'utente (`anche_uguali`), anche quelli che lascia
/// uguali (D403).
fn tenuti(p: &Progetto, versione: u32, da_fase: Option<u32>, anche_uguali: bool) -> Vec<String> {
    let Some(n) = da_fase else {
        return Vec::new();
    };
    let Some((nuovo, _)) = piano_versione(&p.nome, versione) else {
        return Vec::new();
    };
    let mut t = pr::segnati_fatti(p, &nuovo, n);
    if anche_uguali {
        if let Some((vecchio, _)) = piano_di(p) {
            t.extend(pr::tenuti(p, &vecchio, &nuovo, n));
        }
    }
    t.sort();
    t.dedup();
    t
}

/// Un passo nel diario del progetto, e il racconto e il ToDo riscritti.
pub(crate) fn annota(nome: &str, e: Evento) {
    let dir = cartella(nome);
    if let Err(x) = pr::annota(&dir, &e) {
        tracing::warn!(progetto = nome, errore = %x, "il diario del progetto non si scrive");
        return;
    }
    if let Some(p) = leggi(nome) {
        let piano = piano_di(&p).map(|(x, _)| x);
        if let Err(x) = pr::scrivi_racconto(&dir, &pr::racconto(&p, piano.as_ref())) {
            tracing::warn!(progetto = nome, errore = %x, "il racconto del progetto non si scrive");
        }
        if let Some(pi) = &piano {
            scrivi(&dir.join(st::PIANO).join(st::TODO), &st::todo(&p, pi));
        }
    }
}

// ------------------------------------------- la cartella del progetto (D407)

/// Scrive un file del progetto; se non si scrive, lo dice nel log e si va
/// avanti: il lavoro vale piu' del file.
fn scrivi(f: &Path, testo: &str) {
    if let Some(su) = f.parent() {
        let _ = std::fs::create_dir_all(su);
    }
    if let Err(e) = std::fs::write(f, testo) {
        tracing::warn!(file = %f.display(), errore = %e, "un file del progetto non si scrive");
    }
}

/// Aggiunge delle voci in fondo a un file delle cartelle del metodo.
fn aggiungi(f: &Path, voci: &[String]) {
    if voci.is_empty() {
        return;
    }
    use std::io::Write;
    let fatto = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(f)
        .and_then(|mut x| x.write_all(format!("{}\n", voci.join("\n")).as_bytes()));
    if let Err(e) = fatto {
        tracing::warn!(file = %f.display(), errore = %e, "le voci non si scrivono");
    }
}

/// Un errore del progetto, in `errori/errori.md`.
fn errore_nel_progetto(nome: &str, da: &str, testo: &str) {
    let f = cartella(nome).join(st::ERRORI).join(st::FILE_ERRORI);
    aggiungi(&f, &[st::voce(&adesso(), da, testo)]);
}

/// L'indice con le voci nuove.
fn nell_indice(radice: &Path, voci: &[(String, String)], chi: &str) {
    if voci.is_empty() {
        return;
    }
    let f = radice.join(st::INDICE);
    let ora = std::fs::read_to_string(&f).unwrap_or_default();
    scrivi(&f, &st::indice_aggiornato(&ora, voci, chi));
}

/// Le sezioni di una consegna nelle cartelle del metodo e nell'indice.
fn porta_le_sezioni(radice: &Path, da: &str, chi: &str, consegna: &str) {
    let s = st::sezioni(consegna);
    let q = adesso();
    let voci = |v: &[String]| v.iter().map(|x| st::voce(&q, da, x)).collect::<Vec<_>>();
    aggiungi(&radice.join(st::ERRORI).join(st::FILE_ERRORI), &voci(&s.errori));
    aggiungi(&radice.join(st::IDEA).join(st::FILE_IDEE), &voci(&s.idee));
    aggiungi(&radice.join(st::TEST).join(st::FILE_TEST), &voci(&s.test));
    nell_indice(radice, &s.indice, chi);
}

/// Un compito del piano si e' chiuso: la consegna nella sua cartella, le
/// sue sezioni dove vanno, e un compito andato male fra gli errori.
fn consegna_nel_progetto(p: &Progetto, pi: &piano::Piano, id: &str, l: &pr::Lavoro, x: &d::Compito) {
    let radice = cartella(&p.nome);
    if id == st::INCARICO_PAPER {
        if x.stato == d::Stato::Fatto {
            scrivi(&radice.join(st::PAPER), &format!("{}\n", x.esito.trim()));
        }
        return;
    }
    let Some(i) = pi.incarichi().find(|i| i.id == id) else {
        return;
    };
    let rel = st::cartella_del_compito(i);
    scrivi(
        &radice.join(&rel).join("consegna.md"),
        &st::consegna_md(i, &l.dot, l.compito, x.stato, &x.esito),
    );
    let da = format!("compito {} ({})", i.id, l.dot);
    porta_le_sezioni(&radice, &da, &l.dot, &x.esito);
    if x.stato != d::Stato::Fatto {
        errore_nel_progetto(
            &p.nome,
            &da,
            &format!(
                "e' finito {}: {}",
                d::nome_stato(x.stato),
                pr::in_breve(&x.esito).replace('\n', " ")
            ),
        );
    }
}

/// L'APM scrive a Nova: arriva in chat.
fn a_nova(server: &Arc<Server>, testo: &str) {
    if let Err(e) = crate::dot::scrivi(server, d::azienda::NOME_APM, d::DA_NOVA, testo) {
        tracing::warn!(errore = %e, "l'APM non riesce a scrivere a Nova");
    }
}

/// Si ferma, e lo dice a Nova.
fn ferma_e_di(server: &Arc<Server>, nome: &str, perche: &str) {
    annota(
        nome,
        Evento::Fermo {
            quando: adesso(),
            perche: perche.to_string(),
        },
    );
    a_nova(
        server,
        &format!("Il progetto «{nome}» e' fermo: {perche}. Ripartira' quando me lo dirai."),
    );
}

/// Sveglia l'APM: un compito di un progetto si e' chiuso, o e' arrivato il
/// via.
pub fn sveglia(server: &Arc<Server>) {
    server.dots.apm.notify_one();
}

fn apm_c_e() -> Result<(), String> {
    let c = d::Cartella::di(&crate::dot::base(), d::azienda::NOME_APM)?;
    if c.dot()
        .is_ok_and(|x| x.fisso && x.mestiere == d::Mestiere::Apm)
    {
        Ok(())
    } else {
        Err("l'APM non c'e': nasce coi Dot accesi, insieme al resto dell'azienda".into())
    }
}

/// Il progetto su cui si lavora: il primo nato fra quelli aperti. Gli
/// altri aperti aspettano in coda.
fn attivo() -> Option<Progetto> {
    crate::progetti::elenco()
        .iter()
        .filter_map(|n| leggi(n))
        .filter(Progetto::aperto)
        .min_by(|a, b| a.numero.cmp(&b.numero).then(a.nome.cmp(&b.nome)))
}

/// Com'e' un progetto per chi guarda: in coda se non e' quello attivo.
fn come_sta(p: &Progetto, attivo: Option<&Progetto>) -> DoveSta {
    if p.aperto() && attivo.is_some_and(|a| a.nome != p.nome) {
        DoveSta::InCoda
    } else {
        p.dove
    }
}

/// Nova passa un progetto all'APM (`dot.progetto`).
pub fn crea(
    server: &Arc<Server>,
    nome: &str,
    richiesta: &str,
    cartella_file: &str,
    esperimento: bool,
) -> Result<Value, String> {
    crate::dot_accesi::se_spenti()?;
    apm_c_e()?;
    let nome = piano::nome_del_progetto(nome)?;
    if richiesta.trim().is_empty() {
        return Err("all'APM serve sapere cosa si vuole fare".into());
    }
    let cartella_file = cartella_file.trim();
    if !cartella_file.is_empty() && !std::path::Path::new(cartella_file).is_dir() {
        return Err(format!(
            "«{cartella_file}» non e' una cartella: i file del progetto devono esserci"
        ));
    }
    if leggi(&nome).is_some() {
        return Err(format!("il progetto «{nome}» c'e' gia'"));
    }
    if !cartella_file.is_empty() && std::path::Path::new(cartella_file).join("progetto.jsonl").exists() {
        return Err(format!(
            "in «{cartella_file}» c'e' gia' un altro progetto: ognuno ha la sua cartella"
        ));
    }
    let numero = crate::progetti::elenco()
        .iter()
        .filter_map(|n| leggi(n))
        .map(|p| p.numero)
        .max()
        .unwrap_or(0)
        + 1;
    // La cartella la decide l'APM (D407): quella indicata, o
    // Documenti\Dots_Project\<nome>, con la sua struttura.
    let radice = crate::progetti::assicura(&nome, cartella_file)?;
    annota(
        &nome,
        Evento::Creato {
            quando: adesso(),
            numero,
            richiesta: richiesta.trim().to_string(),
            cartella: cartella_file.to_string(),
        },
    );
    if esperimento {
        annota(
            &nome,
            Evento::Modo {
                quando: adesso(),
                esperimento,
            },
        );
    }
    sveglia(server);
    let attivo = attivo();
    let in_coda = attivo.as_ref().is_some_and(|a| a.nome != nome);
    Ok(json!({
        "progetto": nome,
        "cartella": radice.display().to_string(),
        "in_coda": in_coda,
        "nota": if in_coda {
            "c'e' gia' un progetto in corso: questo aspetta che finisca"
        } else {
            "l'APM chiede il piano all'Architetto; quando ha piano e squadra ti chiede il via in chat"
        },
    }))
}

/// L'utente da' il via (`dot.via`), o fa ripartire un progetto fermo. Il
/// tetto, se c'e', sostituisce quello proposto.
pub fn via(server: &Arc<Server>, nome: &str, tetto: Option<f64>) -> Result<Value, String> {
    crate::dot_accesi::se_spenti()?;
    let p =
        leggi(nome.trim()).ok_or_else(|| format!("non c'e' nessun progetto «{}»", nome.trim()))?;
    if let Some(t) = tetto {
        if !(t.is_finite() && t >= 0.0) {
            return Err("il tetto e' un numero di dollari, da zero in su".into());
        }
    }
    let e = match p.dove {
        DoveSta::AspettaIlVia => Evento::Via {
            quando: adesso(),
            tetto: tetto.unwrap_or(p.tetto),
        },
        DoveSta::Fermo => Evento::Ripreso {
            quando: adesso(),
            tetto: tetto.unwrap_or(p.tetto),
        },
        DoveSta::Finito => return Err(format!("il progetto «{}» e' finito", p.nome)),
        _ => {
            return Err(format!(
                "il progetto «{}» non aspetta il via: si sta preparando, o e' gia' in corso",
                p.nome
            ))
        }
    };
    let ripreso = matches!(e, Evento::Ripreso { .. });
    annota(&p.nome, e);
    sveglia(server);
    let p = leggi(&p.nome).unwrap_or(p);
    Ok(json!({ "progetto": p.nome, "ripreso": ripreso, "tetto": p.tetto, "speso": p.speso }))
}

/// L'utente ferma un progetto (`dot.ferma_progetto`): i Dot che ci
/// lavorano si fermano, e i loro compiti si rifaranno alla ripartenza.
pub fn ferma(server: &Arc<Server>, nome: &str, perche: &str) -> Result<Value, String> {
    let p =
        leggi(nome.trim()).ok_or_else(|| format!("non c'e' nessun progetto «{}»", nome.trim()))?;
    if matches!(p.dove, DoveSta::Fermo | DoveSta::Finito) {
        return Err(format!("il progetto «{}» e' gia' fermo o finito", p.nome));
    }
    let perche = if perche.trim().is_empty() {
        "fermato dall'utente".to_string()
    } else {
        format!("fermato dall'utente: {}", perche.trim())
    };
    annota(
        &p.nome,
        Evento::Fermo {
            quando: adesso(),
            perche,
        },
    );
    // Si ferma il compito in corso e si tolgono dalla coda quelli che
    // aspettano (D415): prima un Dot fermato passava al compito dopo dello
    // stesso progetto, e il 13 ottobre l'amministrazione ha aperto un altro
    // Claude Code un minuto dopo lo stop.
    let mut fermati = Vec::new();
    let mut tolti = Vec::new();
    for (incarico, l) in p.lavori.iter().filter(|(_, l)| l.stato.is_none()) {
        if crate::dot::compito_in_corso(server, &l.dot) == Some(l.compito) {
            if crate::dot::ferma(server, &l.dot).is_ok() {
                fermati.push(l.dot.clone());
            }
        } else if crate::dot::ferma_in_coda(
            server,
            &l.dot,
            l.compito,
            &format!("fermato col progetto «{}»", p.nome),
        ) {
            tolti.push(incarico.clone());
        }
    }
    Ok(json!({ "progetto": p.nome, "fermo": true, "dot_fermati": fermati, "tolti_dalla_coda": tolti }))
}

/// Perche' un progetto e' in pausa dopo che NOVA si e' riaccesa (D444).
pub const IN_PAUSA_ALL_AVVIO: &str =
    "NOVA si e' riaccesa: il progetto e' in pausa, e riprende quando lo dici";

/// All'avvio del demone un progetto in corso si mette in pausa (D444, Gio
/// il 6 novembre): i suoi compiti aperti si fermano prima che i Dot
/// ripartano, e si rifaranno col via; Nova chiede all'utente se
/// riprendere. Il 6 novembre, dopo uno spegnimento, S0ex1 e' ripartito da
/// solo e ha lavorato tutto il giorno, consumando il piano di Claude di
/// Gio, che si aspettava una domanda.
pub fn in_pausa_all_avvio(server: &Arc<Server>) {
    for nome in crate::progetti::elenco() {
        let Some(p) = leggi(&nome) else { continue };
        if p.dove != DoveSta::InCorso {
            continue;
        }
        annota(
            &p.nome,
            Evento::Fermo {
                quando: adesso(),
                perche: IN_PAUSA_ALL_AVVIO.to_string(),
            },
        );
        let mut fermati = 0;
        for l in p.lavori.values().filter(|l| l.stato.is_none()) {
            if crate::dot::ferma_prima_di_partire(
                &l.dot,
                l.compito,
                &format!("fermato col progetto «{}»: NOVA si e' riaccesa", p.nome),
            ) {
                fermati += 1;
            }
        }
        tracing::info!(progetto = %p.nome, compiti = fermati, "progetto in pausa all'avvio");
        a_nova(server, &pr::chiedi_se_riprendere(&p.nome, fermati));
    }
}

/// L'utente vuole cambiare qualcosa (`dot.cambia_progetto`, D403). L'APM
/// lascia finire i compiti in corso, non ne affida di nuovi, e chiede
/// all'Architetto di rivedere il piano dalla fase di adesso: le fasi fatte
/// restano. Poi riparte da solo, se il tetto basta; se no chiede il via.
pub fn cambia(server: &Arc<Server>, nome: &str, cosa: &str) -> Result<Value, String> {
    crate::dot_accesi::se_spenti()?;
    let p =
        leggi(nome.trim()).ok_or_else(|| format!("non c'e' nessun progetto «{}»", nome.trim()))?;
    if p.dove == DoveSta::Finito {
        return Err(format!(
            "il progetto «{}» e' finito: per altro lavoro serve un progetto nuovo",
            p.nome
        ));
    }
    if cosa.trim().is_empty() {
        return Err("all'APM serve sapere cosa cambiare".into());
    }
    annota(
        &p.nome,
        Evento::Cambio {
            quando: adesso(),
            cosa: cosa.trim().to_string(),
        },
    );
    sveglia(server);
    let p = leggi(&p.nome).unwrap_or(p);
    let nota = match p.dove {
        DoveSta::InCorso => {
            "l'APM lascia finire i compiti in corso, poi l'Architetto rivede il piano dalla fase \
             di adesso: le fasi fatte restano. Se il tetto basta riparte da solo, se no chiede \
             il via"
        }
        DoveSta::Fermo => "il cambio va all'Architetto quando il progetto riparte, col via",
        _ => "l'Architetto rivede il piano, e poi l'APM ti richiede il via",
    };
    Ok(json!({ "progetto": p.nome, "sta": come_sta(&p, attivo().as_ref()), "nota": nota }))
}

/// Un progetto diventa un esperimento, o smette di esserlo (D440,
/// `dot.cambia_progetto` con `esperimento`). Il piano di adesso resta: vale
/// dal controllo dopo, e dal prossimo piano.
pub fn modo(server: &Arc<Server>, nome: &str, esperimento: bool) -> Result<Value, String> {
    crate::dot_accesi::se_spenti()?;
    let p =
        leggi(nome.trim()).ok_or_else(|| format!("non c'e' nessun progetto «{}»", nome.trim()))?;
    if p.dove == DoveSta::Finito {
        return Err(format!("il progetto «{}» e' finito", p.nome));
    }
    if p.esperimento != esperimento {
        annota(
            &p.nome,
            Evento::Modo {
                quando: adesso(),
                esperimento,
            },
        );
        sveglia(server);
    }
    Ok(json!({
        "progetto": p.nome,
        "esperimento": esperimento,
        "nota": if esperimento {
            "e' un esperimento: il legale guarda solo prima del rilascio, e il prossimo piano non \
             ha compiti di legale e di amministrazione se non prima di un rilascio o di una spesa"
        } else {
            "non e' piu' un esperimento: il legale guarda all'inizio e dopo ogni fase"
        },
    }))
}

/// I progetti, o uno solo col suo racconto (`dot.progetti`).
pub fn stato(nome: &str) -> Result<Value, String> {
    let attivo = attivo();
    if nome.trim().is_empty() {
        let tutti: Vec<Value> = crate::progetti::elenco()
            .iter()
            .filter_map(|n| leggi(n))
            .map(|p| {
                json!({
                    "progetto": p.nome,
                    "cartella": cartella(&p.nome).display().to_string(),
                    "sta": come_sta(&p, attivo.as_ref()),
                    "versione": p.versione,
                    "tetto": p.tetto,
                    "speso": p.speso,
                    "creato": p.creato,
                })
            })
            .collect();
        return Ok(json!({
            "progetti": tutti,
            // Se la scheda video e' di una misura dei Dot (D426).
            "scheda_di_una_misura": crate::scheda::di_una_misura(),
        }));
    }
    let p =
        leggi(nome.trim()).ok_or_else(|| format!("non c'e' nessun progetto «{}»", nome.trim()))?;
    let pi = piano_di(&p);
    Ok(json!({
        "progetto": p.nome,
        "cartella": cartella(&p.nome).display().to_string(),
        "sta": come_sta(&p, attivo.as_ref()),
        "perche_fermo": p.perche_fermo,
        "piano": pi.as_ref().map(|(_, f)| f.clone()),
        "racconto": pr::racconto(&p, pi.as_ref().map(|(x, _)| x)),
    }))
}

// ------------------------------------------------------------- il giro

/// Accende il giro dell'APM: a ogni sveglia, e ogni [`RIGUARDA`], porta
/// avanti il progetto attivo finche' c'e' qualcosa da fare.
pub fn avvia(server: &Arc<Server>) {
    let s = server.clone();
    tokio::spawn(async move {
        // I progetti di prima del D407 vanno nella loro cartella, una volta.
        let _ = tokio::task::spawn_blocking(crate::progetti::sposta_i_vecchi).await;
        loop {
            tokio::select! {
                _ = s.dots.apm.notified() => {}
                _ = tokio::time::sleep(RIGUARDA) => {}
            }
            if !crate::dot_accesi::adesso().accesi || apm_c_e().is_err() {
                continue;
            }
            // Un passo alla volta, finche' ce n'e'.
            for _ in 0..64 {
                let Some(p) = attivo() else { break };
                if !passo(&s, &p).await {
                    break;
                }
            }
            // La scheda video, se e' di una misura (D426).
            la_scheda(&s, misura_aperta()).await;
        }
    });
}

/// Se il progetto attivo, in corso, ha aperto un compito che usa la scheda
/// video (D424, D426).
fn misura_aperta() -> bool {
    attivo()
        .filter(|p| p.dove == DoveSta::InCorso)
        .and_then(|p| piano_di(&p).map(|(pi, _)| p.scheda_aperta(&pi)))
        .unwrap_or(false)
}

/// Segna di chi e' la scheda video (D426): se diventa di una misura, CLM si
/// spegne subito, prima che il Dot cominci.
async fn la_scheda(server: &Arc<Server>, misura: bool) {
    if crate::scheda::segna(misura) {
        crate::clm::spegni(
            &server.ctx.supervisor,
            "la scheda video e' di una misura dei Dot",
        )
        .await;
    }
}

/// Un passo del progetto attivo. `true` se ha fatto qualcosa: allora se ne
/// fa subito un altro.
async fn passo(server: &Arc<Server>, p: &Progetto) -> bool {
    // Un progetto fermo da un mese ha una squadra di allora (D466): chi nel
    // frattempo e' stato licenziato non riceve compiti, si cerca un altro.
    let mut p = p.clone();
    p.dimentica_chi_non_c_e(|dot| {
        d::Cartella::di(&crate::dot::base(), dot)
            .and_then(|c| c.dot())
            .is_ok()
    });
    let p = &p;
    match p.dove {
        DoveSta::Prepara => prepara(server, p).await,
        DoveSta::InCorso => lavora(server, p).await,
        DoveSta::InCoda | DoveSta::AspettaIlVia | DoveSta::Fermo | DoveSta::Finito => false,
    }
}

/// Piano, legale dell'inizio, squadra, proposta.
async fn prepara(server: &Arc<Server>, p: &Progetto) -> bool {
    if p.versione == 0 && p.piano_chiesto.is_none() {
        // Un cambio arrivato prima del primo piano va con la richiesta.
        let richiesta = match &p.cambio {
            Some(c) => format!("{}\nIn piu', l'utente ha chiesto:\n{c}", p.richiesta),
            None => p.richiesta.clone(),
        };
        // L'Architetto legge la cartella del progetto (D407).
        match crate::architetto::chiedi(
            server,
            d::azienda::NOME_APM,
            &p.nome,
            &richiesta,
            &cartella(&p.nome).display().to_string(),
            None,
        ) {
            Ok(v) => {
                let id = v.get("compito").and_then(Value::as_u64).unwrap_or(0);
                annota(
                    &p.nome,
                    Evento::PianoChiesto {
                        quando: adesso(),
                        compito: id,
                        fase: None,
                        da_fase: None,
                        cambio: p.cambio.is_some(),
                        di_nuovo: false,
                    },
                );
            }
            Err(e) => ferma_e_di(
                server,
                &p.nome,
                &format!("il piano non si e' potuto chiedere: {e}"),
            ),
        }
        return true;
    }
    if p.piano_chiesto.is_some() {
        return piano_pronto(server, p);
    }
    if let Some(cosa) = &p.cambio {
        return chiedi_il_cambio(server, p, cosa, 1, piano::Perche::Utente);
    }
    let Some((pi, file)) = piano_di(p) else {
        ferma_e_di(
            server,
            &p.nome,
            &format!("la versione {} del piano non si legge", p.versione),
        );
        return true;
    };
    // Un esperimento (D440): il legale guarda solo prima del rilascio.
    if p.legale_inizio.is_none() && !p.esperimento {
        let materia = format!("Il piano:\n{}", piano::scrivi(&pi));
        return legale(server, p, "all'inizio", &materia, None, false).await;
    }
    if trova_la_squadra(server, p, &pi).await {
        return true;
    }
    if !p.proposto {
        let tetto = pr::tetto_proposto(&pi, ce_consumo());
        a_nova(server, &pr::proposta(p, &pi, &file, tetto));
        annota(
            &p.nome,
            Evento::Proposto {
                quando: adesso(),
                tetto,
            },
        );
        return true;
    }
    false
}

/// Il piano chiesto all'Architetto e' pronto? Se si', lo si prende; se il
/// compito e' andato male, ci si ferma.
fn piano_pronto(server: &Arc<Server>, p: &Progetto) -> bool {
    let Some((id, fase)) = p.piano_chiesto else {
        return false;
    };
    let Ok(c) = d::Cartella::di(&crate::dot::base(), d::azienda::NOME_ARCHITETTO) else {
        return false;
    };
    let Some(compito) = c.compiti().into_iter().find(|x| x.id == id) else {
        ferma_e_di(
            server,
            &p.nome,
            &format!("il compito n. {id} dell'Architetto non c'e'"),
        );
        return true;
    };
    match compito.stato {
        d::Stato::Fatto => {
            spesa(&p.nome, &c, id, "il piano");
            let versione = piano::versioni(&piano::cartella_del_progetto(&cartella(&p.nome)))
                .last()
                .copied()
                .unwrap_or(0);
            // I compiti fatti e uguali restano solo se il piano l'ha cambiato
            // l'utente: una fase che non e' andata si rifa' tutta, anche dove
            // l'Architetto la lascia uguale, se no si giudicherebbero di
            // nuovo le stesse consegne. Fuori che quelli che l'Architetto
            // segna «(fatto)» (D431): il 17 ottobre li scriveva gia' fatti in
            // prosa, e si rifacevano lo stesso, sovrascrivendo le consegne.
            let tenuti = tenuti(p, versione, fase, p.piano_per_cambio);
            annota(
                &p.nome,
                Evento::PianoPronto {
                    quando: adesso(),
                    versione,
                    da_fase: fase,
                    tenuti: tenuti.clone(),
                },
            );
            if p.piano_per_cambio && p.dove == DoveSta::InCorso {
                dopo_il_cambio(server, &p.nome, fase.unwrap_or(1), &tenuti);
            }
            true
        }
        // L'utente l'ha fatto ripartire mentre si aspettava questo piano
        // (D411): la stessa domanda all'Architetto, una volta. Se va male
        // di nuovo, ci si ferma come prima.
        s if s.chiuso() && p.piano_da_richiedere => {
            match crate::dot::affida_all_architetto(server, &compito.testo, d::azienda::NOME_APM) {
                Ok(nuovo) => annota(
                    &p.nome,
                    Evento::PianoChiesto {
                        quando: adesso(),
                        compito: nuovo,
                        fase: if p.piano_per_cambio { None } else { fase },
                        da_fase: if p.piano_per_cambio { fase } else { None },
                        cambio: p.piano_per_cambio,
                        di_nuovo: true,
                    },
                ),
                Err(e) => ferma_e_di(
                    server,
                    &p.nome,
                    &format!("il piano non si e' potuto richiedere: {e}"),
                ),
            }
            true
        }
        s if s.chiuso() => {
            ferma_e_di(
                server,
                &p.nome,
                &format!("il piano non si e' fatto: {}", pr::in_breve(&compito.esito)),
            );
            true
        }
        _ => false,
    }
}

/// Per ogni ruolo del piano senza un Dot, chiede ad AR. `true` se ne ha
/// chiesto uno.
async fn trova_la_squadra(server: &Arc<Server>, p: &Progetto, pi: &piano::Piano) -> bool {
    let Some((ruolo, mestiere)) = p.ruoli_da_trovare(pi).into_iter().next() else {
        return false;
    };
    let bisogno = if mestiere == d::Mestiere::Ricercatore {
        format!("{ruolo} (un ricercatore), per il progetto «{}»", p.nome)
    } else {
        format!("{ruolo}, per il progetto «{}»", p.nome)
    };
    match crate::risorse::assumi(server, &bisogno, "", "").await {
        Ok(v) => match v.get("dot").and_then(Value::as_str) {
            Some(dot) => annota(
                &p.nome,
                Evento::Squadra {
                    quando: adesso(),
                    ruolo,
                    dot: dot.to_string(),
                },
            ),
            None => ferma_e_di(
                server,
                &p.nome,
                &format!("AR non ha detto chi fa «{ruolo}»"),
            ),
        },
        Err(e) => ferma_e_di(
            server,
            &p.nome,
            &format!("AR non ha trovato chi fa «{ruolo}»: {e}"),
        ),
    }
    true
}

/// Chi fa un compito pronto (D422): chi lo fa di solito se e' libero, se no
/// un suo aiuto libero, se no un aiuto nuovo che trova AR. Se AR non ne
/// trova uno libero, il compito va in coda a chi lo fa di solito.
async fn chi_lo_fa(
    server: &Arc<Server>,
    p: &Progetto,
    chi: &piano::Chi,
    occupati: &std::collections::BTreeSet<String>,
) -> Option<String> {
    match p.chi_e_libero(chi, occupati)? {
        pr::ChiLibero::Lui(d) | pr::ChiLibero::Aiuto(d) | pr::ChiLibero::InCoda(d) => Some(d),
        pr::ChiLibero::DaTrovare { ruolo, di } => {
            let ricercatore = d::Cartella::di(&crate::dot::base(), &di)
                .and_then(|c| c.dot())
                .is_ok_and(|x| x.mestiere == d::Mestiere::Ricercatore);
            let bisogno = format!(
                "{ruolo}{}: un aiuto per «{di}», che e' occupato, per il progetto «{}». Fa lo \
                 stesso lavoro, su un altro compito.",
                if ricercatore { " (un ricercatore)" } else { "" },
                p.nome
            );
            match crate::risorse::assumi(server, &bisogno, "", "").await {
                Ok(v) => match v.get("dot").and_then(Value::as_str) {
                    Some(nuovo) if !occupati.contains(nuovo) => {
                        annota(
                            &p.nome,
                            Evento::Squadra {
                                quando: adesso(),
                                ruolo,
                                dot: nuovo.to_string(),
                            },
                        );
                        Some(nuovo.to_string())
                    }
                    _ => Some(di),
                },
                Err(e) => {
                    tracing::warn!(progetto = %p.nome, errore = %e, "AR non trova un aiuto");
                    Some(di)
                }
            }
        }
    }
}

/// Il lavoro, fase dopo fase.
async fn lavora(server: &Arc<Server>, p: &Progetto) -> bool {
    if p.piano_chiesto.is_some() {
        return piano_pronto(server, p);
    }
    // Un piano piu' nuovo su disco: l'ha rivisto l'utente, con Nova. Si
    // lavora su quello, dalla fase di adesso; come per un cambio, i compiti
    // fatti che lascia uguali non si rifanno.
    let ultima = piano::versioni(&piano::cartella_del_progetto(&cartella(&p.nome)))
        .last()
        .copied()
        .unwrap_or(0);
    if ultima > p.versione {
        let da_fase = piano_di(p).and_then(|(pi, _)| p.fase_di_adesso(&pi).map(|f| f.n));
        annota(
            &p.nome,
            Evento::PianoPronto {
                quando: adesso(),
                versione: ultima,
                da_fase,
                tenuti: tenuti(p, ultima, da_fase, true),
            },
        );
        return true;
    }
    let Some((pi, _)) = piano_di(p) else {
        ferma_e_di(
            server,
            &p.nome,
            &format!("la versione {} del piano non si legge", p.versione),
        );
        return true;
    };
    if trova_la_squadra(server, p, &pi).await {
        return true;
    }
    if pr::tetto_toccato(p.speso, p.tetto) {
        ferma_e_di(
            server,
            &p.nome,
            &format!(
                "la spesa, {:.2} $, e' arrivata al {:.0}% del tetto di {:.2} $: dimmi se allargarlo",
                p.speso,
                pr::SOGLIA_DEL_TETTO * 100.0,
                p.tetto
            ),
        );
        return true;
    }
    // I compiti chiusi nel frattempo.
    let mut fatto = false;
    for (id, l) in p.lavori.iter().filter(|(_, l)| l.stato.is_none()) {
        let Ok(c) = d::Cartella::di(&crate::dot::base(), &l.dot) else {
            continue;
        };
        let Some(x) = c.compiti().into_iter().find(|x| x.id == l.compito) else {
            continue;
        };
        if x.stato.chiuso() {
            spesa(&p.nome, &c, l.compito, &format!("il compito {id}"));
            // Fermato o interrotto si rifa': non e' una consegna.
            if !matches!(x.stato, d::Stato::Fermato | d::Stato::Interrotto) {
                consegna_nel_progetto(p, &pi, id, l, &x);
            }
            annota(
                &p.nome,
                Evento::Chiuso {
                    quando: adesso(),
                    incarico: id.clone(),
                    stato: x.stato,
                    esito: pr::in_breve(&x.esito),
                },
            );
            fatto = true;
        }
    }
    if fatto {
        return true;
    }
    // Un cambio chiesto dall'utente (D403), o i dubbi del legale dopo una
    // fase (D438): non si affida altro, si lasciano finire i compiti in
    // corso, e poi l'Architetto rivede il piano dalla fase di adesso.
    let dubbi = p
        .dubbi_da_sistemare
        .as_ref()
        .map(|(n, note)| pr::testo_dei_dubbi(*n, note));
    if p.cambio.is_some() || dubbi.is_some() {
        if p.lavori.values().any(|l| l.stato.is_none()) {
            return false;
        }
        let da = p
            .fase_di_adesso(&pi)
            .map(|f| f.n)
            .unwrap_or_else(|| pi.fasi.iter().map(|f| f.n).max().unwrap_or(0) + 1);
        // Chi chiede si dice (D438): un dubbio del legale non e' una parola
        // dell'utente.
        let (cosa, perche) = match (&p.cambio, dubbi) {
            (Some(c), None) => (c.clone(), piano::Perche::Utente),
            (Some(c), Some(d)) => (
                format!("{c}\n\nE in piu', non lo chiede l'utente: {d}"),
                piano::Perche::Utente,
            ),
            (None, Some(d)) => (d, piano::Perche::Legale),
            (None, None) => return false,
        };
        return chiedi_il_cambio(server, p, &cosa, da, perche);
    }
    // Il legale dopo ogni fase fatta (Gio, 10 ottobre), fuori che in un
    // esperimento (D440).
    if let Some(f) = pi.fasi.iter().find(|f| {
        !p.esperimento && p.fasi.get(&f.n) == Some(&true) && !p.legale_fasi.contains_key(&f.n)
    }) {
        let materia = format!(
            "La fase {} «{}», e quello che ha consegnato:\n{}",
            f.n,
            f.nome,
            p.consegne(f)
        );
        return legale(
            server,
            p,
            &format!("dopo la fase {}", f.n),
            &materia,
            Some(f.n),
            false,
        )
        .await;
    }
    let Some(f) = p.fase_di_adesso(&pi) else {
        return rilascio(server, p, &pi).await;
    };
    if p.fasi.get(&f.n) == Some(&false) {
        // Non e' andata, e la revisione dell'Architetto non e' partita:
        // si chiede (o si ferma, se ne ha avute troppe).
        return rivedi_la_fase(server, p, f.n, "la fase non e' andata").await;
    }
    // I compiti pronti, e quelli sulla scheda video uno alla volta (D424).
    let pronti = p.da_affidare_in(&pi, f);
    if !pronti.is_empty() {
        let radice = cartella(&p.nome);
        // Piu' Dot insieme (D422): chi e' occupato passa il compito a un
        // suo aiuto, e se non ne ha uno libero AR ne trova uno.
        let mut occupati = p.occupati();
        for i in pronti {
            let Some(dot) = chi_lo_fa(server, p, &i.chi, &occupati).await else {
                continue;
            };
            if i.scheda {
                la_scheda(server, true).await;
            }
            occupati.insert(dot.clone());
            // Un compito, una cartella, nel suo reparto (D407).
            let rel = st::cartella_del_compito(i);
            let dentro = radice.join(&rel);
            let _ = std::fs::create_dir_all(dentro.join(st::MATERIALE));
            let esperimento = st::con_esperimento(&i.chi);
            if esperimento && !dentro.join("esperimento.md").exists() {
                scrivi(&dentro.join("esperimento.md"), st::ESPERIMENTO_MD);
            }
            // La squadra e la chat del progetto (D416).
            let gruppo = crate::dot::nel_gruppo_del_progetto(&p.nome, &dot);
            let testo = format!(
                "{}{}{}",
                pr::testo_del_compito(p, &pi, f, i),
                pr::squadra_e_chat(p, &dot, gruppo.as_deref()),
                st::regole(&radice, &rel, esperimento)
            );
            match crate::dot::affida_con(server, &dot, &testo, d::azienda::NOME_APM, None, "") {
                Ok(compito) => {
                    scrivi(&dentro.join("compito.md"), &st::compito_md(&p.nome, f, i, &dot, compito));
                    nell_indice(
                        &radice,
                        &[(format!("{}/", st::relativo(&rel)), format!("compito {}: {}", i.id, i.cosa))],
                        &dot,
                    );
                    annota(
                        &p.nome,
                        Evento::Affidato {
                            quando: adesso(),
                            incarico: i.id.clone(),
                            dot,
                            compito,
                        },
                    )
                }
                Err(e) => {
                    ferma_e_di(
                        server,
                        &p.nome,
                        &format!("il compito {} non si affida a «{dot}»: {e}", i.id),
                    );
                    return true;
                }
            }
        }
        return true;
    }
    if !p.fase_chiusa(f) {
        return false;
    }
    // La fase e' chiusa: si giudica.
    let male = p.andati_male(f);
    if !male.is_empty() {
        let perche = format!("compiti non andati: {}", male.join("; "));
        errore_nel_progetto(
            &p.nome,
            &format!("fase {}", f.n),
            &format!("la fase «{}» non e' andata: {perche}", f.nome),
        );
        annota(
            &p.nome,
            Evento::Fase {
                quando: adesso(),
                n: f.n,
                fatta: false,
                perche: perche.clone(),
            },
        );
        return rivedi_la_fase(server, p, f.n, &perche).await;
    }
    let domanda = pr::domanda_revisione(p, f);
    let Some((detto, cervello)) =
        chiedi_al_grande(server, &p.nome, "la revisione", &domanda, GETTONI_CONTROLLO).await
    else {
        return true;
    };
    let momento = format!("dopo la fase {}", f.n);
    match pr::leggi_revisione(&detto) {
        Some((fatta, perche)) => registra(
            p,
            "revisione",
            &momento,
            Some(f.n),
            &cervello,
            if fatta { "fatta" } else { "non_fatta" },
            &perche,
        ),
        None => registra(
            p,
            "revisione",
            &momento,
            Some(f.n),
            &cervello,
            "illeggibile",
            &pr::in_breve(&detto),
        ),
    }
    match pr::leggi_revisione(&detto) {
        Some((true, perche)) => {
            // Una fase confermata dalla revisione va in analisi/ (D407).
            scrivi(
                &cartella(&p.nome).join(st::ANALISI).join(format!("fase-{}.md", f.n)),
                &st::analisi_fase(p, f, &adesso(), &perche),
            );
            annota(
                &p.nome,
                Evento::Fase {
                    quando: adesso(),
                    n: f.n,
                    fatta: true,
                    perche,
                },
            );
        }
        Some((false, perche)) => {
            errore_nel_progetto(
                &p.nome,
                &format!("fase {}", f.n),
                &format!("la revisione ha bocciato la fase «{}»: {perche}", f.nome),
            );
            annota(
                &p.nome,
                Evento::Fase {
                    quando: adesso(),
                    n: f.n,
                    fatta: false,
                    perche: perche.clone(),
                },
            );
            return rivedi_la_fase(server, p, f.n, &perche).await;
        }
        None => ferma_e_di(
            server,
            &p.nome,
            &format!(
                "la revisione della fase {} non si legge: «{}»",
                f.n,
                pr::in_breve(&detto)
            ),
        ),
    }
    true
}

/// Una fase non e' andata: l'Architetto la rivede, se non l'ha gia' fatto
/// troppe volte.
async fn rivedi_la_fase(server: &Arc<Server>, p: &Progetto, n: u32, perche: &str) -> bool {
    match crate::architetto::chiedi(server, d::azienda::NOME_APM, &p.nome, perche, "", Some(n)) {
        Ok(v) => {
            let id = v.get("compito").and_then(Value::as_u64).unwrap_or(0);
            annota(
                &p.nome,
                Evento::PianoChiesto {
                    quando: adesso(),
                    compito: id,
                    fase: Some(n),
                    da_fase: None,
                    cambio: false,
                    di_nuovo: false,
                },
            );
        }
        Err(e) => ferma_e_di(
            server,
            &p.nome,
            &format!("la fase {n} non e' andata ({perche}), e {e}"),
        ),
    }
    true
}

/// Il cambio chiesto dall'utente va all'Architetto, che rivede il piano da
/// `da_fase` in poi.
fn chiedi_il_cambio(
    server: &Arc<Server>,
    p: &Progetto,
    cosa: &str,
    da_fase: u32,
    perche: piano::Perche,
) -> bool {
    let testo = pr::testo_del_cambio(cosa, Some(da_fase));
    match crate::architetto::chiedi_per(
        server,
        d::azienda::NOME_APM,
        &p.nome,
        &testo,
        &cartella(&p.nome).display().to_string(),
        perche,
    ) {
        Ok(v) => {
            let id = v.get("compito").and_then(Value::as_u64).unwrap_or(0);
            annota(
                &p.nome,
                Evento::PianoChiesto {
                    quando: adesso(),
                    compito: id,
                    fase: None,
                    da_fase: Some(da_fase),
                    cambio: true,
                    di_nuovo: false,
                },
            );
        }
        Err(e) => ferma_e_di(
            server,
            &p.nome,
            &format!("il cambio non si e' potuto chiedere all'Architetto: {e}"),
        ),
    }
    true
}

/// Il piano cambiato in corsa e' pronto: l'APM scrive a Nova cosa cambia, e
/// riparte da solo se il tetto basta; se no si ferma e aspetta il via con
/// un tetto nuovo (Gio, 10 ottobre).
fn dopo_il_cambio(server: &Arc<Server>, nome: &str, da_fase: u32, tenuti: &[String]) {
    let Some(p) = leggi(nome) else { return };
    let Some((nuovo, file)) = piano_di(&p) else {
        return;
    };
    let serve = pr::costo_del_resto(&nuovo, da_fase, tenuti);
    a_nova(server, &pr::dopo_il_cambio(&p, &nuovo, &file, serve));
    if pr::serve_un_tetto_nuovo(&p, serve) {
        annota(
            nome,
            Evento::Fermo {
                quando: adesso(),
                perche: format!(
                    "il piano nuovo costa circa {serve:.2} $ in piu', e col gia' speso ({:.2} $) \
                     passa il tetto di {:.2} $: serve il via con un tetto nuovo",
                    p.speso, p.tetto
                ),
            },
        );
    }
}

/// Tutte le fasi fatte: il paper, il legale, il resoconto, la fine.
async fn rilascio(server: &Arc<Server>, p: &Progetto, pi: &piano::Piano) -> bool {
    if p.legale_rilascio.is_none() {
        // Il paper mette insieme le parti (Gio, 12 ottobre): lo scrive la
        // scrittura, prima che il legale guardi tutto.
        match p.lavori.get(st::INCARICO_PAPER) {
            None => return affida_il_paper(server, p),
            Some(l) if l.stato.is_none() => return false,
            Some(l) if l.stato != Some(d::Stato::Fatto) => {
                ferma_e_di(
                    server,
                    &p.nome,
                    &format!("il paper non si e' fatto: {}", pr::in_breve(&l.esito)),
                );
                return true;
            }
            Some(_) => {}
        }
        let tutte: Vec<String> = pi
            .fasi
            .iter()
            .map(|f| format!("Fase {} «{}»:\n{}", f.n, f.nome, p.consegne(f)))
            .collect();
        let paper = std::fs::read_to_string(cartella(&p.nome).join(st::PAPER)).unwrap_or_default();
        let materia = format!(
            "Tutto quello che il progetto consegna:\n{}\n\nIl paper:\n{}",
            tutte.join("\n\n"),
            pr::in_breve(&paper)
        );
        return legale(server, p, "prima del rilascio", &materia, None, true).await;
    }
    let domanda = pr::domanda_resoconto(p, pi);
    let resoconto = match chiedi_al_grande(
        server,
        &p.nome,
        "il resoconto",
        &domanda,
        GETTONI_RESOCONTO,
    )
    .await
    {
        Some((t, cervello)) if !t.trim().is_empty() => {
            registra(
                p,
                "resoconto",
                "prima del rilascio",
                None,
                &cervello,
                "scritto",
                "",
            );
            t.trim().to_string()
        }
        // Un resoconto si scrive anche senza cervello: le fasi e le
        // consegne, cosi' come sono.
        _ => pr::resoconto_semplice(p, pi),
    };
    scrivi(&cartella(&p.nome).join(st::RESOCONTO), &format!("{resoconto}\n"));
    annota(
        &p.nome,
        Evento::Finito {
            quando: adesso(),
            resoconto: resoconto.clone(),
        },
    );
    a_nova(
        server,
        &format!("Il progetto «{}» e' finito.\n\n{resoconto}", p.nome),
    );
    di_la_fine(server, &p.nome);
    sveglia(server);
    true
}

/// Il paper alla scrittura (D407): un compito con la sua cartella.
fn affida_il_paper(server: &Arc<Server>, p: &Progetto) -> bool {
    let radice = cartella(&p.nome);
    let rel = st::cartella_del_paper();
    let testo = st::testo_del_paper(&p.nome, &radice);
    match crate::dot::affida_con(server, st::REPARTO_PAPER, &testo, d::azienda::NOME_APM, None, "") {
        Ok(compito) => {
            scrivi(
                &radice.join(&rel).join("compito.md"),
                &format!(
                    "# Compito: il paper\n\n- Progetto: {}\n- Chi: {}, compito n. {compito}\n\n{testo}\n",
                    p.nome,
                    st::REPARTO_PAPER
                ),
            );
            annota(
                &p.nome,
                Evento::Affidato {
                    quando: adesso(),
                    incarico: st::INCARICO_PAPER.to_string(),
                    dot: st::REPARTO_PAPER.to_string(),
                    compito,
                },
            );
        }
        Err(e) => ferma_e_di(
            server,
            &p.nome,
            &format!("il paper non si affida alla scrittura: {e}"),
        ),
    }
    true
}

/// A fine progetto, con la voce accesa, una frase detta (D403), come per
/// la consegna di un compito: mai mentre e' aperta una conversazione dal
/// vivo. L'evento `dot.progetto_finito` dice se si e' detta.
fn di_la_fine(server: &Arc<Server>, nome: &str) {
    let cfg = crate::caps_voce::configurazione_utente().unwrap_or_else(|| json!({}));
    let a_voce = crate::dot::si_dice_a_voce(&cfg, crate::live::in_corso());
    let frase = pr::frase_di_fine(nome);
    server.ctx.bus.emit(
        "dot.progetto_finito",
        json!({ "progetto": nome, "voce": frase, "a_voce": a_voce }),
    );
    if a_voce {
        let bus = server.ctx.bus.clone();
        tokio::spawn(async move { crate::caps_voce::annuncia(bus, &frase).await });
    }
}

/// Il legale guarda. Con dei dubbi all'inizio si va avanti, e li vede
/// l'utente nel via; dopo una fase si va avanti, e i dubbi diventano
/// compiti delle fasi che restano (D438, Gio il 4 novembre); prima del
/// rilascio ci si ferma.
async fn legale(
    server: &Arc<Server>,
    p: &Progetto,
    quando: &str,
    materia: &str,
    fase: Option<u32>,
    rilascio: bool,
) -> bool {
    let domanda = pr::domanda_legale(p, quando, materia);
    let Some((detto, cervello)) =
        chiedi_al_grande(server, &p.nome, "il legale", &domanda, GETTONI_CONTROLLO).await
    else {
        return true;
    };
    let letto = pr::leggi_legale(&detto);
    match &letto {
        Some((ok, note)) => registra(
            p,
            "legale",
            quando,
            fase,
            &cervello,
            if *ok { "ok" } else { "problemi" },
            &note.join("; "),
        ),
        None => registra(
            p,
            "legale",
            quando,
            fase,
            &cervello,
            "illeggibile",
            &pr::in_breve(&detto),
        ),
    }
    let Some((ok, note)) = letto else {
        ferma_e_di(
            server,
            &p.nome,
            &format!(
                "la risposta del legale {quando} non si legge: «{}»",
                pr::in_breve(&detto)
            ),
        );
        return true;
    };
    annota(
        &p.nome,
        Evento::Legale {
            quando: adesso(),
            fase,
            rilascio,
            ok,
            note: note.clone(),
        },
    );
    if !ok {
        errore_nel_progetto(
            &p.nome,
            "legale",
            &format!("dubbi {quando}: {}", note.join("; ")),
        );
    }
    if !ok && rilascio {
        ferma_e_di(
            server,
            &p.nome,
            &format!("il legale ha dei dubbi {quando}: {}", note.join("; ")),
        );
    }
    true
}

/// Una domanda al cervello piu' grande che risponde a un indirizzo, o a
/// Claude Code senza mani se la scala non ne ha uno (D405). Se non si puo',
/// il progetto si ferma e lo dice: un controllo che non c'e' non e' un si'.
///
/// Un controllo andato oltre il suo tempo si riprova una volta, col tempo
/// di un compito dei Dot (`dots.secondi_per_compito`), come un compito
/// (D437): il 26 ottobre la revisione della fase 3 di S0ex1 non ha risposto
/// in 900 secondi, e il progetto si e' fermato. Se non risponde nemmeno la
/// seconda volta, si ferma.
async fn chiedi_al_grande(
    server: &Arc<Server>,
    nome: &str,
    chi: &str,
    domanda: &str,
    gettoni: u32,
) -> Option<(String, String)> {
    let mut e = match chiedi_per_il_progetto(nome, chi, domanda, gettoni, false).await {
        Ok(x) => return Some(x),
        Err(e) => e,
    };
    if nova_cervelli::cli::e_tempo_scaduto(&e) {
        annota(
            nome,
            Evento::Riprova {
                quando: adesso(),
                chi: chi.to_string(),
                perche: e.clone(),
            },
        );
        e = match chiedi_per_il_progetto(nome, chi, domanda, gettoni, true).await {
            Ok(x) => return Some(x),
            Err(e) => format!("{e}; era gia' la seconda volta, con piu' tempo"),
        };
    }
    ferma_e_di(server, nome, &e);
    None
}

/// Una domanda al cervello piu' grande per il progetto `nome`, a nome di
/// `chi`: la domanda passa dal guardiano (D417), e la spesa, se c'e', si
/// scrive nel progetto. Torna la risposta e il cervello che l'ha data, o
/// perche' non c'e'. La usano i controlli dell'APM e chi risponde alle
/// domande dei Dot (D419), che non ferma il progetto se non risponde.
/// `piu_tempo` da' a Claude Code e alle CLI il tempo di un compito dei Dot
/// (D437).
pub(crate) async fn chiedi_per_il_progetto(
    nome: &str,
    chi: &str,
    domanda: &str,
    gettoni: u32,
    piu_tempo: bool,
) -> Result<(String, String), String> {
    let mut cfg = nova_configurazione::dove::leggi();
    if piu_tempo {
        cfg = crate::dot::con_piu_tempo(&cfg);
    }
    // Un cervello a indirizzo, o Claude Code senza mani (D405).
    let Some(grande) = crate::giudice::Giudice::dalla_scala(&crate::agente::scala_di(&cfg), |_| false)
    else {
        return Err(format!("{chi} non ha a chi chiedere: {}", crate::giudice::SENZA_GIUDICE));
    };
    let in_casa = grande.in_casa();
    let solo_locale = crate::dalla_configurazione::scala(&cfg).solo_locale;
    // Il pezzo che sembra un segreto si copre, e il resto si guarda (D417).
    let domanda = match crate::custode::da_chiedere(
        Decisione::ControlloDelProgetto,
        chi,
        in_casa,
        domanda,
        solo_locale,
    ) {
        Ok(d) => {
            crate::custode::annota_coperti(chi, &format!("il progetto «{nome}»"), &d.coperti);
            d.domanda
        }
        Err(e) => return Err(format!("{chi} non ha potuto guardare: {e}")),
    };
    let detto = grande
        .chiedi(&domanda, gettoni)
        .await
        .map_err(|e| format!("{chi} non ha risposto: {e}"))?;
    if a_consumo(&cfg, grande.nome()) {
        annota(
            nome,
            Evento::Spesa {
                quando: adesso(),
                usd: stima(&cfg),
                per: chi.to_string(),
            },
        );
    }
    Ok((detto, grande.nome().to_string()))
}

/// Un controllo nel registro delle decisioni (D404).
fn registra(
    p: &Progetto,
    controllo: &str,
    momento: &str,
    fase: Option<u32>,
    cervello: &str,
    esito: &str,
    perche: &str,
) {
    let cfg = nova_configurazione::dove::leggi();
    let riga = crate::decisioni::riga_controllo(
        &adesso(),
        &p.nome,
        controllo,
        momento,
        fase,
        cervello,
        esito,
        perche,
    );
    crate::decisioni::annota(&cfg, &riga);
}

// ------------------------------------------------------------- la spesa

/// La stima di una domanda a consumo, dal pannello.
fn stima(cfg: &Value) -> f64 {
    nova_scala::stima(&crate::dalla_configurazione::scala(cfg))
}

/// Se il gradino con quel nome e' a consumo.
fn a_consumo(cfg: &Value, gradino: &str) -> bool {
    let conf = crate::dalla_configurazione::scala(cfg);
    let recapiti = crate::dalla_configurazione::recapiti(cfg, &|n| std::env::var(n).ok());
    conf.gradino(gradino)
        .is_some_and(|g| crate::caps_cervelli::a_consumo(g, &recapiti))
}

/// Se nella scala c'e' almeno un cervello a consumo: senza, il tetto e'
/// zero.
fn ce_consumo() -> bool {
    let cfg = nova_configurazione::dove::leggi();
    let conf = crate::dalla_configurazione::scala(&cfg);
    let recapiti = crate::dalla_configurazione::recapiti(&cfg, &|n| std::env::var(n).ok());
    conf.tiers
        .iter()
        .any(|g| crate::caps_cervelli::a_consumo(g, &recapiti))
}

/// Quanto e' costato un compito di un Dot: i suoi turni e i voti del capo
/// sui cervelli a consumo, alla stima di una delega. Si annota se non e'
/// zero.
fn spesa(nome: &str, c: &d::Cartella, compito: u64, per: &str) {
    let cfg = nova_configurazione::dove::leggi();
    let diario = std::fs::read_to_string(c.radice.join("diario.jsonl")).unwrap_or_default();
    let mut quante = 0usize;
    for r in diario
        .lines()
        .filter_map(|x| serde_json::from_str::<Value>(x).ok())
    {
        if r.get("compito").and_then(Value::as_u64) != Some(compito) {
            continue;
        }
        let cervello = match r.get("tipo").and_then(Value::as_str) {
            Some("turno") => r.get("cervello"),
            Some("voto") => r.get("deciso_da"),
            _ => None,
        };
        if cervello
            .and_then(Value::as_str)
            .is_some_and(|g| a_consumo(&cfg, g))
        {
            quante += 1;
        }
    }
    if quante > 0 {
        let usd = ((quante as f64 * stima(&cfg)) * 10_000.0).round() / 10_000.0;
        annota(
            nome,
            Evento::Spesa {
                quando: adesso(),
                usd,
                per: per.to_string(),
            },
        );
    }
}
