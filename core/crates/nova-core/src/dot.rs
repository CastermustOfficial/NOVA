//! I Dot nel demone: il ciclo che prende i compiti e li porta a termine (D382).
//!
//! Un Dot e' un collega che lavora da solo (D381, `docs/dots.md`). La sua
//! cartella e le regole della coda stanno in `nova-dot`; qui c'e' chi fa il
//! lavoro: un ciclo per Dot, acceso col demone, che prende il compito piu'
//! vecchio in coda, fa i turni nella conversazione del Dot con gli strumenti
//! del demone, e scrive com'e' andata.
//!
//! **Il turno e' quello di Nova** (`agente::turno_in`), con due differenze
//! che decide l'esecutore: un Dot non chiede il permesso (`permessi::per_un_dot`)
//! e la memoria di NOVA non entra nella sua domanda. I suoi eventi si chiamano
//! `dot.*` e portano il suo nome: l'orb di Nova non deve mettersi a «fare»
//! mentre lavora un altro.
//!
//! **Fermare** un Dot ferma il compito in corso e basta: il turno smette di
//! essere atteso, il compito si chiude come fermato, e il ciclo passa al
//! successivo. Uno strumento gia' partito in un filo suo (un comando) finisce
//! per conto suo, come col «fermati» di Nova. Il «fermati» di Nova
//! (`azione.ferma`) ferma anche i Dot: ferma tutto.
//!
//! **Il modello di casa ha un posto solo** (`n_parallel`, di serie 1): un Dot
//! che lo usa mentre Nova parla aspetta il suo turno nella coda di
//! llama-server, e lo stesso al contrario. Uno dopo l'altro, come ha deciso Gio.
//!
//! **Il vault e' suo** (D381, D383): `dots/<nome>/vault/`, nello stesso
//! formato di quello di NOVA. Gli strumenti di memoria chiamati da un Dot
//! lavorano li' ([`memoria_di`]), e quel che c'e' entra nelle sue domande
//! come la memoria di Nova nelle sue.
//!
//! Un Dot col mestiere di ricercatore lavora a modo suo: il piano, i passi,
//! il revisore, il rapporto (`crate::ricercatore`). L'Architetto anche: fa i
//! piani di sviluppo che gli mette in coda NOVA (`crate::architetto`, D400).
//!
//! **Ogni consegna la giudica il capo** (D401, `crate::pagella`): un voto
//! basso fa rifare il compito un gradino piu' su prima che arrivi a chi
//! l'ha chiesto, e AR, guardando la pagella, sposta il Dot su un cervello
//! piu' leggero o piu' grande.
//!
//! **I permessi li decide il custode** (D384): un Dot che NOVA fa nascere
//! all'avvio, se non c'e', e che non prende compiti. Quando Nova chiederebbe
//! all'utente, un Dot chiede a lui (`crate::custode`). Il Claude Code di un
//! Dot riceve un collegamento legato al Dot con un gettone ([`gettone_di`]):
//! quello che chiede passa dal custode, e la memoria e' quella del Dot.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

use nova_ciclo::Fine;
use nova_dot as d;
use serde_json::{json, Value};
use tokio::sync::Notify;

use crate::agente::{Chi, EsecutoreDemone};
use crate::server::Server;
use crate::sessione::Sessione;

/// Dove stanno i Dot: `dots/` nella cartella di NOVA.
pub fn base() -> PathBuf {
    crate::mondo::cartella_nova().join("dots")
}

/// I Dot accesi.
#[derive(Default)]
pub struct Dots {
    maniglie: std::sync::Mutex<HashMap<String, Arc<Maniglia>>>,
    /// Il vault di ogni Dot, aperto: come quello di Nova, si tiene fra un
    /// turno e l'altro per non rileggere la cartella a ogni domanda.
    vault: std::sync::Mutex<HashMap<String, Arc<crate::memoria::Memoria>>>,
    /// Il gettone di ogni Dot, per legare a lui il collegamento MCP del suo
    /// Claude Code (D384). Nuovo a ogni accensione del demone.
    gettoni: std::sync::Mutex<HashMap<String, String>>,
    /// Sveglia l'APM (D402): un compito di un progetto si e' chiuso, o
    /// l'utente ha dato il via.
    pub(crate) apm: Notify,
    /// I compiti che hanno toccato i file di NOVA (D410): per Dot, il
    /// compito e il motivo, finche' il compito non si chiude.
    colpe: std::sync::Mutex<HashMap<String, (u64, String)>>,
    /// I motori che hanno finito la quota (D414): fino a quando, in secondi
    /// dall'epoca. Serve a dirlo a Nova una volta, non una per Dot.
    quote: std::sync::Mutex<HashMap<String, i64>>,
    /// Le domande fra colleghi che aspettano risposta (D421).
    pub(crate) aperte: std::sync::Mutex<Vec<crate::domande::Aperta>>,
    /// Chi sta aspettando la risposta di chi (D421): due Dot che si
    /// aspettano a vicenda non si devono fermare tutti e due.
    pub(crate) in_attesa: std::sync::Mutex<HashMap<String, String>>,
    /// I Dot che aspettano una risposta dall'utente (D427): il primo
    /// messaggio di Nova a quel Dot e' la risposta.
    pub(crate) per_l_utente:
        std::sync::Mutex<HashMap<String, tokio::sync::oneshot::Sender<String>>>,
    /// Le domande all'utente scadute senza risposta (D439), per Dot: il
    /// progetto, il compito del piano e la domanda. Il primo messaggio di
    /// Nova a quel Dot va anche al progetto, come cambio. Stanno solo in
    /// memoria: dopo un riavvio la risposta va nella posta, come prima.
    pub(crate) scadute: std::sync::Mutex<HashMap<String, (String, String, String)>>,
}

/// Come si parla al ciclo di un Dot.
#[derive(Default)]
pub struct Maniglia {
    /// C'e' un compito nuovo in coda.
    sveglia: Notify,
    /// Ferma il compito in corso.
    ferma: Notify,
    /// Il compito in corso, o zero.
    in_corso: AtomicU64,
}

impl Dots {
    fn maniglia(&self, nome: &str) -> Option<Arc<Maniglia>> {
        self.maniglie.lock().ok()?.get(nome).cloned()
    }

    /// Sveglia il ciclo di un Dot, se e' acceso (D421): un collega gli ha
    /// fatto una domanda, e se e' libero risponde subito.
    pub(crate) fn sveglia(&self, nome: &str) {
        if let Some(m) = self.maniglia(nome) {
            m.sveglia.notify_one();
        }
    }
}

fn cartella(nome: &str) -> Result<d::Cartella, String> {
    d::Cartella::di(&base(), nome)
}

fn adesso() -> String {
    crate::decisioni::adesso()
}

/// Un gettone nuovo: 128 bit dal seme casuale che la libreria standard
/// prende dal sistema per ogni `RandomState`. Non apre niente che il canale
/// del demone non apra gia' (chi ci parla puo' chiamare le capacita' come la
/// persona): serve a legare un collegamento al Dot giusto, e a nessun altro.
fn gettone_nuovo() -> String {
    use std::hash::{BuildHasher, Hasher};
    let mut fuori = String::new();
    for parte in 0..2u8 {
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u8(parte);
        h.write_u128(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0),
        );
        fuori.push_str(&format!("{:016x}", h.finish()));
    }
    fuori
}

/// Il gettone di un Dot, per il collegamento MCP del suo Claude Code.
pub fn gettone_di(server: &Arc<Server>, nome: &str) -> String {
    let Ok(mut g) = server.dots.gettoni.lock() else {
        return String::new();
    };
    g.entry(nome.trim().to_string())
        .or_insert_with(gettone_nuovo)
        .clone()
}

/// Il Dot a cui appartiene un gettone, se e' di uno.
pub fn dot_del_gettone(server: &Arc<Server>, gettone: &str) -> Option<String> {
    if gettone.trim().is_empty() {
        return None;
    }
    let g = server.dots.gettoni.lock().ok()?;
    g.iter()
        .find(|(_, t)| t.as_str() == gettone.trim())
        .map(|(n, _)| n.clone())
}

/// Dove scrivere il collegamento MCP del Claude Code di un Dot: nella sua
/// cartella, non in quello di Nova (`mcp_demone.json`), che un turno di Nova
/// puo' star leggendo nello stesso momento.
pub fn collegamento_di(nome: &str) -> PathBuf {
    cartella(nome)
        .map(|c| c.radice.join("mcp.json"))
        .unwrap_or_else(|_| base().join("_nessuno").join("mcp.json"))
}

/// Il ruolo di un Dot e il compito che sta facendo, per il custode.
pub fn ruolo_e_compito(server: &Arc<Server>, nome: &str) -> (String, String) {
    let Ok(c) = cartella(nome) else {
        return (String::new(), String::new());
    };
    let ruolo = c.dot().map(|d| d.ruolo).unwrap_or_default();
    let in_corso = server
        .dots
        .maniglia(nome.trim())
        .map(|m| m.in_corso.load(Ordering::SeqCst))
        .unwrap_or(0);
    let compito = if in_corso == 0 {
        String::new()
    } else {
        c.compiti()
            .into_iter()
            .find(|x| x.id == in_corso)
            .map(|x| x.testo)
            .unwrap_or_default()
    };
    (ruolo, compito)
}

/// Una riga nel diario del custode: ogni permesso che decide.
pub fn diario_del_custode(riga: &Value) {
    if let Ok(c) = cartella(nova_dot::custode::NOME_CUSTODE) {
        if let Err(e) = c.diario(riga) {
            tracing::warn!(errore = %e, "il diario del custode non si scrive");
        }
    }
}

/// Fa nascere il custode dei permessi, se non c'e' (D384).
fn assicura_il_custode() {
    let Ok(c) = cartella(nova_dot::custode::NOME_CUSTODE) else {
        return;
    };
    if c.esiste() {
        return;
    }
    let custode = d::Dot {
        nome: nova_dot::custode::NOME_CUSTODE.into(),
        ruolo: nova_dot::custode::RUOLO.into(),
        nato: adesso(),
        mestiere: d::Mestiere::Custode,
        capo: String::new(),
        fisso: false,
        assunto: false,
        cervello: String::new(),
    };
    if let Err(e) = c.crea(&custode) {
        tracing::warn!(errore = %e, "il custode dei permessi non nasce");
    }
}

/// Fa nascere i posti fissi dell'azienda che mancano (D395): la direzione e
/// i reparti. Torna i nomi di quelli nati.
///
/// Un Dot dell'utente che si chiama gia' come un posto resta com'e', e quel
/// posto resta vuoto: NOVA non tocca un Dot che non ha fatto nascere lei. Se
/// e' l'APM, non nasce nessuno: tutti gli altri l'avrebbero come capo.
fn assicura_l_azienda() -> Vec<String> {
    use nova_dot::azienda;
    let mut nati = Vec::new();
    for p in &azienda::POSTI {
        let Ok(c) = cartella(p.nome) else {
            continue;
        };
        if c.esiste() {
            if !c.dot().is_ok_and(|x| x.fisso) {
                tracing::warn!(
                    dot = p.nome,
                    "un Dot dell'utente si chiama come un posto fisso dell'azienda: resta com'e', e il posto resta vuoto"
                );
                if p.nome == azienda::NOME_APM {
                    return nati;
                }
            }
            continue;
        }
        match c.crea(&azienda::dot_del_posto(p, &adesso())) {
            Ok(()) => nati.push(p.nome.to_string()),
            Err(e) => tracing::warn!(dot = p.nome, errore = %e, "un posto dell'azienda non nasce"),
        }
    }
    nati
}

/// Chi e' e cosa fa un Dot che non prende compiti, se lo e': per dire di no
/// a chi gli affida, gli scrive o lo mette in un gruppo.
fn a_parte(c: &d::Cartella) -> Option<(&'static str, &'static str)> {
    c.dot().ok().and_then(|x| x.mestiere.a_parte())
}

/// Dove sta il vault di un Dot. Un nome che non e' un nome di Dot non ha un
/// vault: torna una cartella dentro `dots/` che non esiste, mai il vault di
/// Nova.
pub fn vault_di(nome: &str) -> PathBuf {
    cartella(nome)
        .map(|c| c.vault())
        .unwrap_or_else(|_| base().join("_nessuno").join("vault"))
}

/// La memoria di un Dot e la configurazione che la apre: quella di NOVA con
/// `kb.vault_path` che punta al vault del Dot. Il resto della sezione `kb`
/// vale com'e': spenta per Nova vuol dire spenta anche per i Dot.
pub fn memoria_di(
    server: &Arc<Server>,
    nome: &str,
    cfg: &Value,
) -> Result<(Arc<crate::memoria::Memoria>, Value), String> {
    let c = cartella(nome)?;
    if !c.esiste() {
        return Err(format!(
            "non c'e' nessun Dot che si chiama «{}»",
            nome.trim()
        ));
    }
    c.prepara()?;
    let mut cfg = cfg.clone();
    if !cfg.get("kb").is_some_and(Value::is_object) {
        cfg["kb"] = json!({});
    }
    cfg["kb"]["vault_path"] = json!(c.vault().to_string_lossy());
    let m = server
        .dots
        .vault
        .lock()
        .map_err(|_| "il vault dei Dot e' bloccato".to_string())?
        .entry(nome.trim().to_string())
        .or_default()
        .clone();
    Ok((m, cfg))
}

/// Accende i cicli di tutti i Dot che ci sono. Lo chiama il demone
/// all'avvio.
///
/// La direzione e i reparti nascono coi Dot accesi (D395). Spenti, si
/// aspetta che li riaccendano, guardando ogni tanto come fa il ciclo.
pub fn avvia_tutti(server: &Arc<Server>) {
    assicura_il_custode();
    if crate::dot_accesi::adesso().accesi {
        assicura_l_azienda();
    } else {
        let s = server.clone();
        tokio::spawn(async move {
            while !crate::dot_accesi::adesso().accesi {
                tokio::time::sleep(SPENTI_RIGUARDA).await;
            }
            for nome in assicura_l_azienda() {
                avvia(&s, &nome);
                s.ctx.bus.emit("dot.creato", json!({ "dot": nome }));
            }
        });
    }
    // I file che solo NOVA scrive (D410): prima che un Dot cominci, quello
    // che c'e' si adotta; poi li si guarda mentre i Dot lavorano.
    crate::intoccabili::avvia(server);
    // Un progetto in corso si mette in pausa, prima che i Dot riprendano i
    // suoi compiti, e Nova chiede all'utente se riprendere (D444).
    crate::apm::in_pausa_all_avvio(server);
    for nome in d::elenco(&base()) {
        avvia(server, &nome);
    }
    // L'APM porta avanti i progetti (D402).
    crate::apm::avvia(server);
    // AR guarda chi e' fermo da troppo (D398): all'accensione e poi ogni
    // tanto, coi Dot accesi.
    let s = server.clone();
    tokio::spawn(async move {
        loop {
            if crate::dot_accesi::adesso().accesi {
                crate::risorse::licenzia_i_fermi(&s);
            }
            tokio::time::sleep(crate::risorse::RIGUARDA_I_FERMI).await;
        }
    });
}

/// Accende il ciclo di un Dot, se non e' gia' acceso. Prima rimette in coda
/// i compiti rimasti a meta' da un riavvio, o li chiude se sono stati
/// ripresi troppe volte (`nova_dot::alla_ripartenza`).
fn avvia(server: &Arc<Server>, nome: &str) {
    let Ok(c) = cartella(nome) else {
        return;
    };
    // Un Dot nato col D382 non ha ancora il vault e i rapporti.
    if let Err(errore) = c.prepara() {
        tracing::warn!(dot = nome, %errore, "le cartelle del Dot non si creano");
    }
    // Il custode non ha una coda: risponde quando un Dot gli chiede. Nemmeno
    // la direzione e il legale: il loro lavoro arriva coi progetti (D395).
    // L'Architetto si': i piani che gli chiede NOVA (D400).
    if c.dot().is_ok_and(|x| !x.mestiere.ha_una_coda()) {
        return;
    }
    let maniglia = {
        let Ok(mut m) = server.dots.maniglie.lock() else {
            return;
        };
        if m.contains_key(nome) {
            return;
        }
        let nuova = Arc::new(Maniglia::default());
        m.insert(nome.to_string(), nuova.clone());
        nuova
    };
    for e in d::alla_ripartenza(&c.compiti(), &adesso()) {
        if let Err(errore) = c.annota(&e) {
            tracing::warn!(dot = nome, %errore, "non ho potuto rimettere in coda un compito");
        }
        server
            .ctx
            .bus
            .emit("dot.compito", json!({ "dot": nome, "id": e.id, "stato": e.stato, "esito": e.esito }));
    }
    tokio::spawn(ciclo(server.clone(), nome.to_string(), maniglia));
}

/// Fa nascere un Dot e ne accende il ciclo. `mestiere` vuoto vuol dire
/// generico (`nova_dot::Mestiere::da`). `capo` vuoto vuol dire nessun capo;
/// se c'e', e' un Dot che c'e' gia' e prende compiti (D388).
pub fn crea(
    server: &Arc<Server>,
    nome: &str,
    ruolo: &str,
    mestiere: &str,
    capo: &str,
) -> Result<Value, String> {
    nasce(server, nome, ruolo, mestiere, capo, false)
}

/// Come [`crea`], per un Dot che assume AR (D397): `assunto` e' vero, ed e'
/// solo lui che AR puo' licenziare da solo.
pub fn nasce(
    server: &Arc<Server>,
    nome: &str,
    ruolo: &str,
    mestiere: &str,
    capo: &str,
    assunto: bool,
) -> Result<Value, String> {
    crate::dot_accesi::se_spenti()?;
    let c = cartella(nome)?;
    if d::nome_valido(nome)? == nova_dot::custode::NOME_CUSTODE {
        return Err(format!(
            "«{}» e' il custode dei permessi: lo fa nascere NOVA, ed e' uno solo",
            nova_dot::custode::NOME_CUSTODE
        ));
    }
    if let Some(p) = nova_dot::azienda::posto(nome) {
        return Err(format!(
            "«{}» e' un posto fisso dell'azienda dei Dot: lo fa nascere NOVA, ed e' uno solo",
            p.nome
        ));
    }
    if ruolo.trim().is_empty() {
        return Err("un Dot ha bisogno di un ruolo: e' quello che lo fa essere lui".into());
    }
    let capo = capo.trim();
    capo_valido(nome, capo)?;
    let dot = d::Dot {
        nome: d::nome_valido(nome)?,
        ruolo: ruolo.trim().to_string(),
        nato: adesso(),
        mestiere: d::Mestiere::da(mestiere)?,
        capo: capo.to_string(),
        fisso: false,
        assunto,
        cervello: String::new(),
    };
    c.crea(&dot)?;
    avvia(server, &dot.nome);
    server.ctx.bus.emit("dot.creato", json!({ "dot": dot.nome }));
    serde_json::to_value(&dot).map_err(|e| e.to_string())
}

/// Se `capo` puo' essere il capo di `nome`: vuoto (nessun capo), o un Dot
/// che c'e', prende compiti, non e' lui, e non sta sotto di lui (un giro
/// A capo di B capo di A non finirebbe mai di consegnare).
pub(crate) fn capo_valido(nome: &str, capo: &str) -> Result<(), String> {
    let (nome, capo) = (nome.trim(), capo.trim());
    if capo.is_empty() {
        return Ok(());
    }
    if capo == nome {
        return Err("un Dot non puo' essere il capo di se stesso".into());
    }
    let cc = cartella(capo)?;
    if !cc.esiste() {
        return Err(format!("il capo «{capo}» non c'e': prima nasce il capo, poi i sottoposti"));
    }
    if let Some((chi, cosa)) = a_parte(&cc) {
        return Err(format!("{chi} non ha sottoposti: {cosa}"));
    }
    let mut sopra = capo.to_string();
    for _ in 0..64 {
        let Some(su) = cartella(&sopra).ok().and_then(|c| c.dot().ok()).map(|d| d.capo) else {
            break;
        };
        if su.is_empty() {
            break;
        }
        if su == nome {
            return Err(format!("«{capo}» sta gia' sotto «{nome}»: sarebbe un giro"));
        }
        sopra = su;
    }
    Ok(())
}

/// Cambia il capo di un Dot che c'e' (D397): lo fa AR quando lo riprende. I
/// posti fissi dell'azienda non si spostano.
pub fn cambia_capo(nome: &str, capo: &str) -> Result<(), String> {
    let c = cartella(nome)?;
    let mut dot = c.dot()?;
    if dot.fisso {
        return Err(format!("«{}» e' un posto fisso dell'azienda: il suo capo non cambia", dot.nome));
    }
    if dot.capo == capo.trim() {
        return Ok(());
    }
    capo_valido(&dot.nome, capo)?;
    dot.capo = capo.trim().to_string();
    c.riscrivi(&dot)
}

/// Da' a un Dot il suo cervello (D401): lo fa AR quando lo assume o lo
/// riprende, e quando la pagella dice di spostarlo. Nella pagella resta il
/// cambio, col perche': da li' si contano i voti da capo. Lo stesso cervello
/// di prima non cambia niente.
pub fn cambia_cervello(nome: &str, cervello: &str, perche: &str) -> Result<(), String> {
    let c = cartella(nome)?;
    let mut dot = c.dot()?;
    let cervello = cervello.trim();
    if dot.cervello == cervello {
        return Ok(());
    }
    let da = std::mem::replace(&mut dot.cervello, cervello.to_string());
    c.riscrivi(&dot)?;
    c.annota_pagella(&d::pagella::Riga::Cervello {
        quando: adesso(),
        da,
        a: cervello.to_string(),
        perche: perche.trim().to_string(),
    })
}

/// Mette un compito in coda e sveglia il Dot. Torna subito, col numero del
/// compito: chi affida non aspetta.
pub fn affida(server: &Arc<Server>, nome: &str, testo: &str, da: &str) -> Result<u64, String> {
    affida_per(server, nome, testo, da, None)
}

/// Come [`affida`], per un pezzo del compito `padre` di un capo (D388): nella
/// coda del capo si annota il pezzo, e il suo compito, finiti i turni,
/// aspettera' che il pezzo si chiuda.
pub fn affida_per(
    server: &Arc<Server>,
    nome: &str,
    testo: &str,
    da: &str,
    padre: Option<d::Rif>,
) -> Result<u64, String> {
    affida_con(server, nome, testo, da, padre, "")
}

/// Come [`affida_per`], col cervello che AR ha scelto per tutto il compito
/// (D397). Vuoto: decide il Dot.
pub fn affida_con(
    server: &Arc<Server>,
    nome: &str,
    testo: &str,
    da: &str,
    padre: Option<d::Rif>,
    cervello: &str,
) -> Result<u64, String> {
    crate::dot_accesi::se_spenti()?;
    let c = cartella(nome)?;
    if !c.esiste() {
        return Err(format!("non c'e' nessun Dot che si chiama «{}»", nome.trim()));
    }
    if let Some((chi, cosa)) = a_parte(&c) {
        return Err(format!("{chi} non prende compiti: {cosa}"));
    }
    if testo.trim().is_empty() {
        return Err("un compito vuoto non e' un compito".into());
    }
    metti_in_coda(server, &c, nome, testo, da, padre, cervello)
}

/// Mette in coda all'Architetto un piano da fare (D400). Lui non prende
/// compiti a mano: glieli da' NOVA, quando Nova (`da` e' `nova`) o l'APM
/// (D402) chiede un piano, col testo di `nova_dot::piano::Richiesta`.
pub(crate) fn affida_all_architetto(
    server: &Arc<Server>,
    testo: &str,
    da: &str,
) -> Result<u64, String> {
    use nova_dot::azienda::NOME_ARCHITETTO;
    crate::dot_accesi::se_spenti()?;
    let c = cartella(NOME_ARCHITETTO)?;
    if !c.dot().is_ok_and(|x| x.fisso && x.mestiere == d::Mestiere::Architetto) {
        return Err(
            "l'Architetto non c'e': nasce coi Dot accesi, insieme al resto dell'azienda".into(),
        );
    }
    if testo.trim().is_empty() {
        return Err("un piano senza richiesta non e' un piano".into());
    }
    metti_in_coda(server, &c, NOME_ARCHITETTO, testo, da, None, "")
}

/// Scrive il compito in coda, lo annota nella squadra del capo se e' un
/// pezzo del suo, e sveglia il Dot. I controlli li ha fatti chi chiama.
fn metti_in_coda(
    server: &Arc<Server>,
    c: &d::Cartella,
    nome: &str,
    testo: &str,
    da: &str,
    padre: Option<d::Rif>,
    cervello: &str,
) -> Result<u64, String> {
    let da = if da.trim().is_empty() { "utente" } else { da.trim() };
    let id = c.affida_con(testo.trim(), da, &adesso(), padre.clone(), cervello)?;
    if let Some(p) = &padre {
        let nota = d::Nota {
            id: p.id,
            quando: adesso(),
            nota: d::Squadra::Affidato { dot: nome.trim().to_string(), compito: id },
        };
        cartella(&p.dot)?.annota_squadra(&nota)?;
    }
    // Un Dot nato mentre il demone era spento, o scritto a mano: si accende
    // qui, al primo compito.
    avvia(server, nome.trim());
    if let Some(m) = server.dots.maniglia(nome.trim()) {
        m.sveglia.notify_one();
    }
    server
        .ctx
        .bus
        .emit("dot.compito", json!({ "dot": nome.trim(), "id": id, "stato": "affidato" }));
    Ok(id)
}

/// Se un Dot sta aspettando la risposta dell'utente a una sua domanda
/// (D429): la sua scheda nell'harness lo dice.
pub fn aspetta_l_utente(server: &Arc<Server>, nome: &str) -> bool {
    server
        .dots
        .per_l_utente
        .lock()
        .is_ok_and(|m| m.contains_key(nome.trim()))
}

/// Da' a un Dot che la aspetta la risposta dell'utente (D427), nel compito
/// che la aspetta. `false` se non ne aspetta nessuna.
pub(crate) fn consegna_la_risposta(server: &Arc<Server>, nome: &str, testo: &str) -> bool {
    let aspetta = server
        .dots
        .per_l_utente
        .lock()
        .ok()
        .and_then(|mut m| m.remove(nome.trim()));
    aspetta.is_some_and(|tx| tx.send(testo.trim().to_string()).is_ok())
}

/// Chi e' un Dot e com'e' la sua coda.
pub fn stato(server: &Arc<Server>, nome: &str) -> Result<Value, String> {
    let c = cartella(nome)?;
    let dot = c.dot()?;
    let in_corso = server
        .dots
        .maniglia(&dot.nome)
        .map(|m| m.in_corso.load(Ordering::SeqCst))
        .unwrap_or(0);
    Ok(json!({
        "dot": dot,
        "acceso": server.dots.maniglia(&dot.nome).is_some(),
        "in_corso": if in_corso == 0 { Value::Null } else { json!(in_corso) },
        "compiti": c.compiti(),
        "sottoposti": sottoposti(&dot.nome),
        "posta_da_leggere": c.non_letta().len(),
        "gruppi": nova_dot::gruppi::elenco(&base())
            .into_iter()
            .filter(|g| g.membri.contains(&dot.nome))
            .map(|g| g.nome)
            .collect::<Vec<_>>(),
    }))
}

/// I Dot che ci sono, ognuno con quanti compiti ha in coda.
pub fn elenco(server: &Arc<Server>) -> Value {
    let dots: Vec<Value> = d::elenco(&base())
        .into_iter()
        .filter_map(|n| {
            let c = cartella(&n).ok()?;
            let dot = c.dot().ok()?;
            let coda = c.compiti();
            let in_corso = server
                .dots
                .maniglia(&n)
                .map(|m| m.in_corso.load(Ordering::SeqCst))
                .unwrap_or(0);
            Some(json!({
                "nome": dot.nome,
                "ruolo": dot.ruolo,
                "mestiere": dot.mestiere,
                "prende_compiti": dot.mestiere.prende_compiti(),
                "fisso": dot.fisso,
                "capo": dot.capo,
                "in_coda": coda.iter().filter(|c| c.stato == d::Stato::Affidato).count(),
                "in_corso": if in_corso == 0 { Value::Null } else { json!(in_corso) },
            }))
        })
        .collect();
    let gruppi: Vec<Value> = nova_dot::gruppi::elenco(&base())
        .into_iter()
        .map(|g| json!({ "nome": g.nome, "membri": g.membri }))
        .collect();
    json!({ "dots": dots, "gruppi": gruppi })
}

/// Scrive un messaggio (D388). `da` e' `nova` o il Dot che scrive; `a` e'
/// `nova`, un Dot, o `gruppo:<nome>`. Il messaggio va nella posta: il Dot lo
/// legge al prossimo compito, non subito, come ha scelto Gio. A Nova arriva
/// in chat. In un gruppo scrivono Nova e i membri.
pub fn scrivi(server: &Arc<Server>, da: &str, a: &str, testo: &str) -> Result<Value, String> {
    use nova_dot::gruppi::{self, Destinatario};
    crate::dot_accesi::se_spenti()?;
    if testo.trim().is_empty() {
        return Err("un messaggio vuoto non dice niente".into());
    }
    let quando = adesso();
    // Chi scrive, se e' un Dot, si tiene la copia di quel che manda: nella
    // sua chat nell'harness si vede anche quello (D391).
    let evento = |a: &str| {
        if da != d::DA_NOVA {
            if let Err(e) = cartella(da).and_then(|c| c.spedito(da, a, testo.trim(), &quando)) {
                tracing::warn!(dot = da, errore = %e, "la copia del messaggio mandato non si scrive");
            }
        }
        server
            .ctx
            .bus
            .emit("dot.messaggio", json!({ "da": da, "a": a, "testo": testo.trim() }));
    };
    match gruppi::destinatario(a)? {
        Destinatario::Nova => {
            if da == d::DA_NOVA {
                return Err("Nova non scrive a se stessa".into());
            }
            evento(d::DA_NOVA);
            Ok(json!({ "a": d::DA_NOVA, "consegnato": true }))
        }
        Destinatario::Dot(nome) => {
            if nome == da {
                return Err("un Dot non scrive a se stesso".into());
            }
            let c = cartella(&nome)?;
            if !c.esiste() {
                return Err(format!("non c'e' nessun Dot che si chiama «{nome}»"));
            }
            if let Some((chi, cosa)) = a_parte(&c) {
                return Err(format!("{chi} non legge la posta: {cosa}"));
            }
            // La risposta dell'utente a una sua domanda (D427): gli arriva
            // subito, nel compito che la aspetta, e non anche nella posta.
            if da == d::DA_NOVA && consegna_la_risposta(server, &nome, testo) {
                evento(&nome);
                return Ok(json!({
                    "a": nome,
                    "consegnato": true,
                    "nota": "era la risposta che aspettava: continua il compito"
                }));
            }
            let n = c.imbuca(da, &nome, testo.trim(), &quando)?;
            evento(&nome);
            // La risposta a una domanda scaduta (D439): il compito e' andato
            // avanti con un'ipotesi, e la risposta va al progetto come
            // cambio, oltre che nella posta.
            if da == d::DA_NOVA {
                let scaduta = server
                    .dots
                    .scadute
                    .lock()
                    .ok()
                    .and_then(|mut m| m.remove(&nome));
                if let Some((progetto, incarico, domanda)) = scaduta {
                    let cosa =
                        nova_dot::domande::risposta_in_ritardo(&nome, &incarico, &domanda, testo);
                    match crate::apm::cambia(server, &progetto, &cosa) {
                        Ok(v) => {
                            return Ok(json!({
                                "a": nome,
                                "messaggio": n,
                                "cambio": progetto,
                                "nota": format!(
                                    "la sua domanda era scaduta e il compito e' andato avanti: la \
                                     risposta va anche al progetto «{progetto}» come cambio ({})",
                                    v.get("nota").and_then(Value::as_str).unwrap_or("")
                                ),
                            }));
                        }
                        Err(e) => tracing::warn!(
                            dot = %nome, progetto = %progetto, errore = %e,
                            "la risposta in ritardo non va al progetto"
                        ),
                    }
                }
            }
            Ok(json!({ "a": nome, "messaggio": n, "nota": "lo leggera' al prossimo compito" }))
        }
        Destinatario::Gruppo(g) => {
            let gruppo = gruppi::leggi(&base(), &g)?;
            if da != d::DA_NOVA && !gruppo.membri.iter().any(|m| m == da) {
                return Err(format!("{da} non e' nel gruppo «{g}»: ci scrivono Nova e i membri"));
            }
            let a = format!("gruppo:{g}");
            let (_, gia) = gruppi::chat(&base(), &g)?;
            gruppi::scrivi(
                &base(),
                &g,
                &d::Messaggio {
                    n: gia as u64 + 1,
                    da: da.to_string(),
                    a: a.clone(),
                    testo: testo.trim().to_string(),
                    quando: quando.clone(),
                },
            )?;
            let mut a_chi = Vec::new();
            for m in gruppo.membri.iter().filter(|m| m.as_str() != da) {
                if let Ok(c) = cartella(m) {
                    if c.esiste() && c.imbuca(da, &a, testo.trim(), &quando).is_ok() {
                        a_chi.push(m.clone());
                    }
                }
            }
            evento(&a);
            Ok(json!({ "a": a, "membri": a_chi, "nota": "lo leggeranno al prossimo compito" }))
        }
        Destinatario::Piu(nomi) => {
            // A piu' Dot insieme, senza un gruppo (D392): e' la chat «fra di
            // loro». Si controllano tutti prima di imbucare a qualcuno.
            for n in &nomi {
                if n == da {
                    return Err("un Dot non scrive a se stesso: togli il tuo nome".into());
                }
                let c = cartella(n)?;
                if !c.esiste() {
                    return Err(format!("non c'e' nessun Dot che si chiama «{n}»"));
                }
                if let Some((chi, cosa)) = a_parte(&c) {
                    return Err(format!("{chi} non legge la posta: {cosa}"));
                }
            }
            let a = gruppi::piu(&nomi);
            for n in &nomi {
                cartella(n)?.imbuca(da, &a, testo.trim(), &quando)?;
            }
            evento(&a);
            Ok(json!({ "a": a, "membri": nomi, "nota": "lo leggeranno al prossimo compito" }))
        }
    }
}

/// Fa nascere un gruppo, o ne cambia i membri (D388). I membri sono Dot che
/// ci sono e prendono compiti. `da` e' chi lo fa: Nova (o l'utente
/// dall'harness), o un capo, che lo fa solo coi suoi sottoposti e cambia
/// solo i gruppi che ha fatto lui (D392).
pub fn gruppo(nome: &str, membri: &[String], da: &str) -> Result<Value, String> {
    use nova_dot::gruppi;
    crate::dot_accesi::se_spenti()?;
    let prima = gruppi::leggi(&base(), nome).ok();
    if da != d::DA_NOVA {
        let suoi = sottoposti(da);
        if suoi.is_empty() {
            return Err(format!(
                "{da} non ha sottoposti: un Dot fa un gruppo solo coi suoi, e i gruppi \
                 degli altri li fa Nova"
            ));
        }
        if let Some(fuori) = membri.iter().find(|m| m.trim() != da && !suoi.iter().any(|s| s == m.trim())) {
            return Err(format!(
                "«{}» non e' un tuo sottoposto: fai un gruppo solo coi tuoi ({})",
                fuori.trim(),
                suoi.join(", ")
            ));
        }
        if let Some(g) = &prima {
            if g.da != da {
                return Err(format!("il gruppo «{}» non l'hai fatto tu: lo cambia chi l'ha fatto", g.nome));
            }
        }
    }
    for m in membri {
        let c = cartella(m)?;
        if !c.esiste() {
            return Err(format!("non c'e' nessun Dot che si chiama «{}»", m.trim()));
        }
        if let Some((chi, cosa)) = a_parte(&c) {
            return Err(format!("{chi} non sta nei gruppi: {cosa}"));
        }
    }
    let (nato, chi) = match &prima {
        Some(g) => (g.nato.clone(), g.da.clone()),
        None => (adesso(), if da == d::DA_NOVA { String::new() } else { da.to_string() }),
    };
    let g = gruppi::salva(
        &base(),
        &gruppi::Gruppo { nome: nome.trim().to_string(), membri: membri.to_vec(), nato, da: chi },
    )?;
    serde_json::to_value(&g).map_err(|e| e.to_string())
}

/// Mette un Dot nella chat del suo progetto (D416), e la fa nascere se non
/// c'e': un gruppo col nome del progetto, fatto dall'APM. Torna il nome del
/// gruppo, o `None` se il Dot non puo' starci o il gruppo non si scrive.
///
/// Il 13 ottobre Gio non ha visto nessun messaggio fra i Dot di S0ex1: a un
/// Dot si diceva solo chi era il suo capo e chi i suoi sottoposti, e quelli
/// dei reparti non ne hanno. Lavoravano da soli, e parlavano solo con l'APM.
pub fn nel_gruppo_del_progetto(progetto: &str, dot: &str) -> Option<String> {
    use nova_dot::gruppi;
    let nome = gruppi::nome_valido_gruppo(progetto).ok()?;
    let c = cartella(dot).ok().filter(d::Cartella::esiste)?;
    if a_parte(&c).is_some() {
        return None;
    }
    let prima = gruppi::leggi(&base(), &nome).ok();
    let mut membri = prima.as_ref().map(|g| g.membri.clone()).unwrap_or_default();
    if membri.iter().any(|m| m == dot) {
        return Some(nome);
    }
    membri.push(dot.to_string());
    let g = gruppi::Gruppo {
        nome: nome.clone(),
        membri,
        nato: prima.as_ref().map_or_else(adesso, |g| g.nato.clone()),
        da: prima.map_or_else(|| d::azienda::NOME_APM.to_string(), |g| g.da),
    };
    match gruppi::salva(&base(), &g) {
        Ok(_) => Some(nome),
        Err(e) => {
            tracing::warn!(progetto, dot, errore = %e, "la chat del progetto non si scrive");
            None
        }
    }
}

/// Un gruppo, con gli ultimi messaggi della chat.
pub fn stato_gruppo(nome: &str) -> Result<Value, String> {
    use nova_dot::gruppi;
    let g = gruppi::leggi(&base(), nome)?;
    let (chat, quanti) = gruppi::chat(&base(), &g.nome)?;
    Ok(json!({ "gruppo": g, "chat": chat, "messaggi": quanti }))
}

/// Un Dot ha usato uno strumento: se ha toccato dei file, si scrivono nella
/// sua cartella e lo si dice all'harness (D391). Il percorso si scioglie come
/// lo scioglie lo strumento (`~`, `%VAR%`, `$VAR`), cosi' nell'harness si apre.
pub fn annota_file(server: &Arc<Server>, nome: &str, strumento: &str, argomenti: &Value) {
    let toccati = d::vista::toccati(strumento, argomenti);
    if toccati.is_empty() {
        return;
    }
    let Ok(c) = cartella(nome) else {
        return;
    };
    let compito = compito_in_corso(server, nome).unwrap_or(0);
    for (percorso, come) in toccati {
        let percorso = nova_strumenti::file_disco::Percorso::nuovo(&percorso)
            .map(|p| p.scritto.display().to_string())
            .unwrap_or(percorso);
        let t = d::vista::Tocco {
            quando: adesso(),
            compito,
            percorso: percorso.clone(),
            come,
            strumento: strumento.to_string(),
        };
        if let Err(e) = c.tocca(&t) {
            tracing::warn!(dot = nome, errore = %e, "il file toccato non si scrive");
            continue;
        }
        server
            .ctx
            .bus
            .emit("dot.file", json!({ "dot": nome, "percorso": percorso, "come": come }));
    }
}

/// Come sta un Dot, in una parola, per l'organigramma: `custode`,
/// `su_chiamata` (la direzione e il legale, D395), `lavora`, `aspetta` (i
/// suoi sottoposti), `in_coda` o `libero`.
fn come_sta(dot: &d::Dot, coda: &[d::Compito], in_corso: u64) -> &'static str {
    if dot.mestiere == d::Mestiere::Custode {
        "custode"
    } else if in_corso != 0 {
        // Anche l'Architetto, quando fa un piano (D400).
        "lavora"
    } else if !dot.mestiere.prende_compiti() {
        "su_chiamata"
    } else if coda.iter().any(|c| c.stato == d::Stato::InAttesa) {
        "aspetta"
    } else if coda.iter().any(|c| c.stato == d::Stato::Affidato) {
        "in_coda"
    } else {
        "libero"
    }
}

/// Le prime parole di un compito, per l'organigramma.
fn in_breve(testo: &str) -> String {
    const PAROLE: usize = 140;
    let t: String = testo.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() <= PAROLE {
        t
    } else {
        format!("{}…", t.chars().take(PAROLE).collect::<String>())
    }
}

/// Tutto quello che la vista dei Dot nell'harness mostra a sinistra (D391):
/// se sono accesi, i Dot con il capo e come stanno, i gruppi, e i file che
/// hanno toccato. Si legge anche coi Dot spenti: guardare non costa niente.
pub fn vista(server: &Arc<Server>) -> Value {
    let mut tocchi: Vec<(String, d::vista::Tocco)> = Vec::new();
    let dots: Vec<Value> = d::elenco(&base())
        .into_iter()
        .filter_map(|n| {
            let c = cartella(&n).ok()?;
            let dot = c.dot().ok()?;
            let coda = c.compiti();
            let in_corso = compito_in_corso(server, &n).unwrap_or(0);
            let ora = coda
                .iter()
                .find(|x| x.id == in_corso)
                .or_else(|| coda.iter().find(|x| x.stato == d::Stato::InAttesa));
            tocchi.extend(c.tocchi().into_iter().map(|t| (n.clone(), t)));
            Some(json!({
                "nome": dot.nome,
                "ruolo": dot.ruolo,
                "mestiere": dot.mestiere,
                "capo": dot.capo,
                "prende_compiti": dot.mestiere.prende_compiti(),
                "fisso": dot.fisso,
                "cervello": dot.cervello,
                "a_parte": dot.mestiere.detto_a_parte(),
                "sta": come_sta(&dot, &coda, in_corso),
                // La cartella del compito, se e' di un progetto: l'albero dal
                // vivo dice chi ci lavora (D418).
                "compito": ora.map(|x| json!({
                    "id": x.id, "testo": in_breve(&x.testo), "stato": x.stato,
                    "cartella": d::struttura::cartella_dal_testo(&x.testo)
                        .map(|p| p.display().to_string()),
                })),
                "in_coda": coda.iter().filter(|x| x.stato == d::Stato::Affidato).count(),
                "fatti": coda.iter().filter(|x| x.stato == d::Stato::Fatto).count(),
                "posta_da_leggere": c.non_letta().len(),
                // Aspetta la risposta dell'utente a una sua domanda (D429).
                "aspetta_te": aspetta_l_utente(server, &n),
            }))
        })
        .collect();
    let gruppi: Vec<Value> = nova_dot::gruppi::elenco(&base())
        .into_iter()
        .map(|g| {
            let (_, messaggi) = nova_dot::gruppi::chat(&base(), &g.nome).unwrap_or_default();
            json!({ "nome": g.nome, "membri": g.membri, "messaggi": messaggi })
        })
        .collect();
    json!({
        "accesi": crate::dot_accesi::adesso(),
        "dots": dots,
        "gruppi": gruppi,
        "file": d::vista::riassumi(&tocchi),
        "conversazioni": conversazioni(),
    })
}

/// Quanti orari dei messaggi degli altri porta ogni conversazione: bastano
/// alla pagina per contare quelli nuovi.
const ORARI_PER_CONTARE: usize = 20;

/// Le conversazioni, come la lista delle chat di Teams (D392): una con ogni
/// Dot, una per gruppo (con quello dentro cui sta, se e' interno), e una per
/// ogni chat «fra di loro». Per ognuna, l'ultimo messaggio e gli orari dei
/// messaggi che non ha scritto Nova, per contare i nuovi.
fn conversazioni() -> Vec<Value> {
    let ultimo = |m: Option<&d::Messaggio>| {
        m.map(|m| json!({ "da": m.da, "testo": in_breve(&m.testo), "quando": m.quando }))
    };
    let orari = |ms: &[&d::Messaggio]| -> Vec<String> {
        let loro: Vec<String> = ms
            .iter()
            .filter(|m| m.da != d::DA_NOVA)
            .map(|m| m.quando.clone())
            .collect();
        let da = loro.len().saturating_sub(ORARI_PER_CONTARE);
        loro[da..].to_vec()
    };
    let mut fuori = Vec::new();
    let mut tutta: Vec<d::Messaggio> = Vec::new();
    for n in d::elenco(&base()) {
        let Ok(c) = cartella(&n) else { continue };
        let Ok(dot) = c.dot() else { continue };
        let posta = c.posta();
        tutta.extend(posta.iter().cloned());
        // E quello che ha mandato (D421): le domande fra colleghi e le loro
        // risposte stanno solo li', perche' non finiscano due volte nella
        // posta di chi le ha gia' avute nel compito. Un messaggio che sta
        // anche nella posta di chi l'ha ricevuto conta una volta.
        tutta.extend(c.inviati());
        if !dot.mestiere.prende_compiti() {
            continue;
        }
        // La chat con Nova: quello che lei (o l'utente) gli ha scritto da
        // solo, i compiti che gli ha dato, e quello che lui le ha scritto.
        let mut ms: Vec<d::Messaggio> = posta
            .into_iter()
            .filter(|m| m.da == d::DA_NOVA && m.a == dot.nome)
            .collect();
        ms.extend(c.inviati().into_iter().filter(|m| m.a == d::DA_NOVA));
        ms.extend(c.compiti().into_iter().filter(|x| x.da == d::DA_NOVA).map(|x| d::Messaggio {
            n: 0,
            da: d::DA_NOVA.into(),
            a: dot.nome.clone(),
            testo: format!("compito n. {}: {}", x.id, x.testo),
            quando: x.affidato,
        }));
        ms.sort_by(|a, b| a.quando.cmp(&b.quando));
        let refs: Vec<&d::Messaggio> = ms.iter().collect();
        fuori.push(json!({
            "tipo": "dot",
            "chiave": dot.nome,
            "membri": [dot.nome],
            "ultimo": ultimo(ms.last()),
            "loro": orari(&refs),
        }));
    }
    let gruppi = nova_dot::gruppi::elenco(&base());
    for g in &gruppi {
        let (chat, _) = nova_dot::gruppi::chat(&base(), &g.nome).unwrap_or_default();
        let refs: Vec<&d::Messaggio> = chat.iter().collect();
        fuori.push(json!({
            "tipo": "gruppo",
            "chiave": g.nome,
            "membri": g.membri,
            "da": g.da,
            "dentro": d::vista::dentro(g, &gruppi),
            "ultimo": ultimo(chat.last()),
            "loro": orari(&refs),
        }));
    }
    for (chi, ms) in d::vista::fra_di_loro(&tutta) {
        let refs: Vec<&d::Messaggio> = ms.iter().collect();
        fuori.push(json!({
            "tipo": "fra",
            "chiave": nova_dot::gruppi::piu(&chi),
            "membri": chi,
            "ultimo": ultimo(ms.last()),
            "loro": orari(&refs),
        }));
    }
    fuori
}

/// Una chat «fra di loro» (D392): i Dot che ci sono, scritti con la virgola,
/// e i loro messaggi. Una chat appena aperta dall'harness, senza messaggi,
/// e' vuota ma c'e': i Dot devono esistere.
pub fn fra(chi: &str) -> Result<Value, String> {
    let membri = match nova_dot::gruppi::destinatario(chi)? {
        nova_dot::gruppi::Destinatario::Piu(m) => m,
        _ => return Err(format!("«{chi}» non e' una chat fra piu' Dot: servono almeno due nomi")),
    };
    for m in &membri {
        if !cartella(m)?.esiste() {
            return Err(format!("non c'e' nessun Dot che si chiama «{m}»"));
        }
    }
    let mut tutta: Vec<d::Messaggio> = Vec::new();
    for n in d::elenco(&base()) {
        if let Ok(c) = cartella(&n) {
            tutta.extend(c.posta());
            tutta.extend(c.inviati());
        }
    }
    let messaggi = d::vista::fra_di_loro(&tutta)
        .into_iter()
        .find(|(c, _)| *c == membri)
        .map(|(_, ms)| ms)
        .unwrap_or_default();
    Ok(json!({ "membri": membri, "messaggi": messaggi }))
}

/// La scheda di un Dot nell'harness (D391): chi e', i compiti coi loro passi
/// e i rapporti, la posta che riceve (con quella gia' letta), i messaggi che
/// manda, e i file che tocca.
pub fn scheda(server: &Arc<Server>, nome: &str) -> Result<Value, String> {
    let c = cartella(nome)?;
    if !c.esiste() {
        return Err(format!("non c'e' nessun Dot che si chiama «{}»", nome.trim()));
    }
    let dot = c.dot()?;
    let coda = c.compiti();
    let in_corso = compito_in_corso(server, &dot.nome).unwrap_or(0);
    let letta = c.letta_fino_a();
    let compiti: Vec<Value> = coda
        .iter()
        .map(|x| {
            let mut v = serde_json::to_value(x).unwrap_or(Value::Null);
            let r = c.rapporto(x.id);
            v["rapporto"] = if r.is_file() { json!(r.display().to_string()) } else { Value::Null };
            v
        })
        .collect();
    let posta: Vec<Value> = c
        .posta()
        .into_iter()
        .map(|m| {
            let letto = m.n <= letta;
            let mut v = serde_json::to_value(m).unwrap_or(Value::Null);
            v["letto"] = json!(letto);
            v
        })
        .collect();
    let tocchi: Vec<(String, d::vista::Tocco)> =
        c.tocchi().into_iter().map(|t| (dot.nome.clone(), t)).collect();
    Ok(json!({
        "dot": dot,
        "acceso": server.dots.maniglia(&dot.nome).is_some(),
        "sta": come_sta(&dot, &coda, in_corso),
        "in_corso": if in_corso == 0 { Value::Null } else { json!(in_corso) },
        "compiti": compiti,
        "sottoposti": sottoposti(&dot.nome),
        "gruppi": nova_dot::gruppi::elenco(&base())
            .into_iter()
            .filter(|g| g.membri.contains(&dot.nome))
            .map(|g| g.nome)
            .collect::<Vec<_>>(),
        "posta": posta,
        "inviati": c.inviati(),
        "passi": c.passi(),
        "file": d::vista::riassumi(&tocchi),
        // Aspetta la risposta dell'utente a una sua domanda (D429): la
        // scheda lo dice, e il bottone principale diventa il messaggio.
        "aspetta_te": aspetta_l_utente(server, &dot.nome),
    }))
}

/// Quanto di un rapporto si legge con un compito: il resto sta nel file.
pub const RAPPORTO_LETTO: usize = 20_000;

/// Un compito di un Dot, con l'esito intero e, se c'e', il rapporto.
pub fn compito(nome: &str, id: u64) -> Result<Value, String> {
    let c = cartella(nome)?;
    if !c.esiste() {
        return Err(format!("non c'e' nessun Dot che si chiama «{}»", nome.trim()));
    }
    let Some(compito) = c.compiti().into_iter().find(|x| x.id == id) else {
        return Err(format!("{} non ha un compito n. {id}", nome.trim()));
    };
    let file = c.rapporto(id);
    let rapporto = std::fs::read_to_string(&file).ok().map(|t| {
        let tagliato = t.chars().count() > RAPPORTO_LETTO;
        let testo: String = t.chars().take(RAPPORTO_LETTO).collect();
        // Un taglio si dichiara sempre (D129).
        json!({
            "file": file.display().to_string(),
            "testo": testo,
            "tagliato": tagliato,
        })
    });
    Ok(json!({ "dot": nome.trim(), "compito": compito, "rapporto": rapporto }))
}

/// Ferma il compito in corso di un Dot. `true` se ce n'era uno.
pub fn ferma(server: &Arc<Server>, nome: &str) -> Result<bool, String> {
    let c = cartella(nome)?;
    if !c.esiste() {
        return Err(format!("non c'e' nessun Dot che si chiama «{}»", nome.trim()));
    }
    let Some(m) = server.dots.maniglia(nome.trim()) else {
        return Ok(false);
    };
    let ce_ne_era = m.in_corso.load(Ordering::SeqCst) != 0;
    m.ferma.notify_waiters();
    Ok(ce_ne_era)
}

/// Toglie dalla coda di un Dot un compito che non e' ancora cominciato
/// (D415): lo si chiude «fermato», e chi l'ha affidato lo rifa' quando
/// riparte. Uno gia' cominciato o chiuso non si tocca: `false`.
/// Ferma un compito aperto (in coda, in corso o in attesa dei sottoposti)
/// prima che il ciclo del Dot parta (D444): all'avvio del demone nessun
/// compito sta girando, e quello rimasto «in corso» sul disco si
/// riprenderebbe.
pub fn ferma_prima_di_partire(nome: &str, id: u64, perche: &str) -> bool {
    let Ok(c) = cartella(nome) else {
        return false;
    };
    let aperto = c
        .compiti()
        .into_iter()
        .find(|x| x.id == id)
        .is_some_and(|x| {
            matches!(
                x.stato,
                d::Stato::Affidato | d::Stato::InCorso | d::Stato::InAttesa
            )
        });
    aperto
        && c.annota(&d::Evento {
            id,
            stato: d::Stato::Fermato,
            quando: adesso(),
            testo: String::new(),
            da: String::new(),
            esito: perche.to_string(),
            padre: None,
            cervello: String::new(),
        })
        .is_ok()
}

pub fn ferma_in_coda(server: &Arc<Server>, nome: &str, id: u64, perche: &str) -> bool {
    let Ok(c) = cartella(nome) else {
        return false;
    };
    let Some(x) = c.compiti().into_iter().find(|x| x.id == id) else {
        return false;
    };
    if x.stato != d::Stato::Affidato || compito_in_corso(server, nome) == Some(id) {
        return false;
    }
    let fatto = c
        .annota(&d::Evento {
            id,
            stato: d::Stato::Fermato,
            quando: adesso(),
            testo: String::new(),
            da: String::new(),
            esito: perche.to_string(),
            padre: None,
            cervello: String::new(),
        })
        .is_ok();
    if fatto {
        server.ctx.bus.emit(
            "dot.compito",
            json!({ "dot": nome, "id": id, "stato": d::Stato::Fermato, "esito": perche }),
        );
    }
    fatto
}

/// Ogni quanto un Dot spento guarda se l'hanno riacceso.
const SPENTI_RIGUARDA: std::time::Duration = std::time::Duration::from_secs(5);

/// Il ciclo di un Dot: un compito alla volta, per sempre.
async fn ciclo(server: Arc<Server>, nome: String, m: Arc<Maniglia>) {
    loop {
        let Ok(c) = cartella(&nome) else {
            return;
        };
        // Licenziato (D398): la cartella e' in archivio, e il ciclo finisce.
        if !c.esiste() {
            return;
        }
        // Coi Dot spenti (D389) non si prende niente: si riguarda ogni
        // tanto, e riaccesi si riparte da dove si era.
        if !crate::dot_accesi::adesso().accesi {
            tokio::time::sleep(SPENTI_RIGUARDA).await;
            continue;
        }
        let coda = c.compiti();
        let Some(compito) = d::prossimo(&coda).cloned() else {
            // Libero, con dei colleghi che aspettano una risposta (D421):
            // risponde adesso, poi aspetta.
            if !crate::domande::aspettano(&server, &nome).is_empty() {
                crate::domande::rispondi_da_libero(&server, &c, &nome).await;
            }
            m.sveglia.notified().await;
            continue;
        };
        // Come comincia: un compito in attesa riprende con gli esiti dei
        // sottoposti; e in coda la squadra e la posta arrivata (D388). La
        // posta si segna letta qui, quando entra nella domanda.
        let riprende = d::pronto(&compito);
        let dot = c.dot().ok();
        let capo = dot.as_ref().map(|x| x.capo.clone()).unwrap_or_default();
        let (posta, letta) = d::con_la_posta("", &c.non_letta());
        // E le domande dei colleghi che aspettano la sua risposta (D421).
        let aggiunta = format!(
            "{}{posta}{}",
            d::squadra(&capo, &sottoposti(&nome)),
            d::domande::domande_per_te(&crate::domande::aspettano(&server, &nome))
        );
        if let Some(n) = letta {
            let _ = c.segna_letta(n);
        }
        let _ = c.annota(&d::Evento {
            id: compito.id,
            stato: d::Stato::InCorso,
            quando: adesso(),
            testo: String::new(),
            da: String::new(),
            esito: String::new(),
            padre: None,
            cervello: String::new(),
        });
        // Prima di cominciare (D410): senza altri al lavoro i file di NOVA
        // si adottano, con altri al lavoro si guardano.
        crate::intoccabili::guarda(&server);
        m.in_corso.store(compito.id, Ordering::SeqCst);
        server
            .ctx
            .bus
            .emit("dot.compito", json!({ "dot": nome, "id": compito.id, "stato": "in_corso" }));
        let _ = c.diario(&json!({ "quando": adesso(), "compito": compito.id, "tipo": "comincia" }));

        let fermato = m.ferma.notified();
        tokio::pin!(fermato);
        fermato.as_mut().enable();
        // Il lavoro gira in un compito suo: la domanda a un cervello in HTTP
        // aspetta dentro `block_in_place`, e nello stesso compito il «ferma»
        // non verrebbe guardato finche' la risposta non arriva. Da fuori lo
        // si abbandona subito, e si annulla al primo punto in cui si ferma.
        let (s2, c2, n2, comp2) = (server.clone(), c.clone(), nome.clone(), compito.clone());
        let mut lavoro = tokio::spawn(async move {
            lavora_e_giudica(&s2, &c2, &n2, &comp2, riprende, &aggiunta).await
        });
        let (mut stato, mut esito) = tokio::select! {
            r = &mut lavoro => r.unwrap_or_else(|e| (d::Stato::Fallito, format!("il lavoro si e' rotto: {e}"))),
            _ = &mut fermato => {
                lavoro.abort();
                (d::Stato::Fermato, "fermato da chi lo supervisiona".to_string())
            }
        };
        // Il lavoro e' finito, e il Dot conta ancora come al lavoro: se ha
        // toccato i file di NOVA, tornano com'erano e il compito non e'
        // andato (D410).
        crate::intoccabili::guarda(&server);
        if let Some(motivo) = crate::intoccabili::colpa_di(&server, &nome, compito.id) {
            let _ = c.diario(&json!({
                "quando": adesso(), "compito": compito.id, "tipo": "ha_toccato_nova",
            }));
            stato = d::Stato::Fallito;
            esito = format!("{motivo}\n\n{esito}");
        }
        m.in_corso.store(0, Ordering::SeqCst);
        // Finito bene, ma con pezzi affidati di cui non ha ancora l'esito:
        // il compito aspetta, e il Dot passa al prossimo (D388).
        let adesso_compito = c.compiti().into_iter().find(|x| x.id == compito.id);
        if stato == d::Stato::Fatto && adesso_compito.as_ref().is_some_and(d::da_aspettare) {
            let attesi: Vec<String> = adesso_compito
                .iter()
                .flat_map(|x| x.attende.iter())
                .filter(|x| !x.letto)
                .map(|x| format!("{} n. {}", x.dot, x.id))
                .collect();
            let nota = format!("aspetta: {}", attesi.join(", "));
            let _ = c.annota(&d::Evento {
                id: compito.id,
                stato: d::Stato::InAttesa,
                quando: adesso(),
                testo: String::new(),
                da: String::new(),
                esito: nota.clone(),
                padre: None,
                cervello: String::new(),
            });
            let _ = c.diario(&json!({
                "quando": adesso(), "compito": compito.id, "tipo": "aspetta", "chi": attesi,
            }));
            server.ctx.bus.emit(
                "dot.compito",
                json!({ "dot": nome, "id": compito.id, "stato": d::Stato::InAttesa, "esito": nota }),
            );
            // Se intanto hanno gia' consegnato tutti, si riprende subito.
            m.sveglia.notify_one();
            continue;
        }
        // Ha aspettato troppe volte: si chiude con quel che ha, e lo si dice.
        let esito = match adesso_compito.as_ref().and_then(d::senza_aspettare_oltre) {
            Some(nota) if stato == d::Stato::Fatto => format!("{esito}\n\n{nota}"),
            _ => esito,
        };
        let _ = c.annota(&d::Evento {
            id: compito.id,
            stato,
            quando: adesso(),
            testo: String::new(),
            da: String::new(),
            esito: esito.clone(),
            padre: None,
            cervello: String::new(),
        });
        let _ = c.diario(&json!({
            "quando": adesso(), "compito": compito.id, "tipo": "finisce", "stato": stato,
        }));
        server.ctx.bus.emit(
            "dot.compito",
            json!({ "dot": nome, "id": compito.id, "stato": stato, "esito": esito }),
        );
        // Il compito aveva il cervello scelto da AR: com'e' andata torna nel
        // registro, accanto alla scelta (D397).
        if !compito.cervello.is_empty() {
            crate::risorse::esito(&nome, &compito, stato);
        }
        if nova_dot::consegna::di_nova(&compito) {
            consegna(&server, &nome, &compito, stato, &esito);
        }
        // Un compito di un progetto: l'APM guarda subito cosa viene dopo
        // (D402).
        if compito.da == nova_dot::azienda::NOME_APM {
            crate::apm::sveglia(&server);
        }
        if let Some(p) = &compito.padre {
            consegna_al_capo(&server, p, &nome, compito.id, stato, &esito);
        }
    }
}

/// Spegne il ciclo di un Dot che sta per andarsene (D398): lo toglie dai
/// Dot accesi, dimentica il suo vault e il suo gettone, e lo sveglia perche'
/// veda che la sua cartella non c'e' piu'.
pub(crate) fn spegni(server: &Arc<Server>, nome: &str) {
    let m = server.dots.maniglie.lock().ok().and_then(|mut m| m.remove(nome));
    if let Ok(mut v) = server.dots.vault.lock() {
        v.remove(nome);
    }
    if let Ok(mut g) = server.dots.gettoni.lock() {
        g.remove(nome);
    }
    if let Some(m) = m {
        m.sveglia.notify_one();
    }
}

/// Il compito che un Dot sta facendo adesso, se ne fa uno.
pub fn compito_in_corso(server: &Arc<Server>, nome: &str) -> Option<u64> {
    let id = server.dots.maniglia(nome)?.in_corso.load(Ordering::SeqCst);
    (id != 0).then_some(id)
}

/// Chi sta lavorando adesso, e a quale compito, in ordine di nome.
pub(crate) fn al_lavoro(server: &Arc<Server>) -> Vec<(String, u64)> {
    let mut chi: Vec<(String, u64)> = server
        .dots
        .maniglie
        .lock()
        .map(|m| {
            m.iter()
                .map(|(n, x)| (n.clone(), x.in_corso.load(Ordering::SeqCst)))
                .filter(|(_, id)| *id != 0)
                .collect()
        })
        .unwrap_or_default();
    chi.sort();
    chi
}

/// Il compito `id` di `nome` ha toccato i file di NOVA (D410).
pub(crate) fn segna_colpa(server: &Arc<Server>, nome: &str, id: u64, motivo: &str) {
    if let Ok(mut c) = server.dots.colpe.lock() {
        c.insert(nome.to_string(), (id, motivo.to_string()));
    }
}

/// Il motivo, se il compito `id` di `nome` ha toccato i file di NOVA. Si
/// toglie: vale per un compito solo.
pub(crate) fn prendi_colpa(server: &Arc<Server>, nome: &str, id: u64) -> Option<String> {
    let mut c = server.dots.colpe.lock().ok()?;
    match c.get(nome) {
        Some((x, _)) if *x == id => c.remove(nome).map(|(_, m)| m),
        _ => None,
    }
}

/// I sottoposti di un Dot: quelli che lo hanno come capo, in ordine.
pub fn sottoposti(nome: &str) -> Vec<String> {
    d::elenco(&base())
        .into_iter()
        .filter(|n| cartella(n).ok().and_then(|c| c.dot().ok()).is_some_and(|x| x.capo == nome))
        .collect()
}

/// Un pezzo e' chiuso: l'esito torna al compito del capo, e il capo si
/// sveglia, che se era l'ultimo pezzo riprende (D388).
fn consegna_al_capo(
    server: &Arc<Server>,
    padre: &d::Rif,
    nome: &str,
    id: u64,
    stato: d::Stato,
    esito: &str,
) {
    let nota = d::Nota {
        id: padre.id,
        quando: adesso(),
        nota: d::Squadra::Consegnato {
            dot: nome.to_string(),
            compito: id,
            stato,
            esito: esito.to_string(),
        },
    };
    match cartella(&padre.dot).and_then(|c| c.annota_squadra(&nota)) {
        Ok(()) => {}
        Err(e) => {
            tracing::warn!(dot = nome, capo = %padre.dot, errore = %e, "la consegna al capo non si scrive");
            return;
        }
    }
    server.ctx.bus.emit(
        "dot.squadra",
        json!({ "dot": nome, "id": id, "capo": padre.dot, "compito_del_capo": padre.id, "stato": stato }),
    );
    if let Some(m) = server.dots.maniglia(&padre.dot) {
        m.sveglia.notify_one();
    }
}

/// Un compito di Nova e' chiuso: l'utente lo sa in chat e, se la voce e'
/// accesa, a voce (D387). La chat la scrive il guscio, dall'evento
/// `dot.consegna`; la voce la dice il demone. Mentre e' aperta una
/// conversazione con Gemini Live si scrive soltanto: due voci insieme non si
/// capiscono.
fn consegna(server: &Arc<Server>, nome: &str, compito: &d::Compito, stato: d::Stato, esito: &str) {
    let Some(a) = nova_dot::consegna::avviso(nome, compito, stato, esito) else {
        return;
    };
    let cfg = crate::caps_voce::configurazione_utente().unwrap_or_else(|| json!({}));
    let a_voce = si_dice_a_voce(&cfg, crate::live::in_corso());
    server.ctx.bus.emit(
        "dot.consegna",
        json!({
            "dot": nome,
            "id": compito.id,
            "stato": stato,
            "chat": a.chat,
            "voce": a.voce,
            "a_voce": a_voce,
        }),
    );
    if a_voce {
        let bus = server.ctx.bus.clone();
        tokio::spawn(async move { crate::caps_voce::annuncia(bus, &a.voce).await });
    }
}

/// Se una consegna si dice anche a voce: la voce e' accesa nel pannello, ha
/// un motore, e non c'e' una conversazione dal vivo in corso.
pub fn si_dice_a_voce(cfg: &Value, live_in_corso: bool) -> bool {
    let voce = cfg.get("voice");
    let accesa = voce
        .and_then(|v| v.get("enabled"))
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let motore = voce
        .and_then(|v| v.get("tts_engine"))
        .and_then(Value::as_str)
        .unwrap_or("locale");
    accesa && motore != "none" && !live_in_corso
}

/// La conversazione di un Dot: quella salvata, se c'e' e si legge; se no
/// una nuova, col prompt che dice chi e'.
/// Quanto tempo ha almeno una CLI, o Claude Code, per un compito di un Dot
/// (D410): mezz'ora. La chat ha il tempo della CLI (`timeout`, di serie
/// 600 s); un compito che scarica pagine e scrive relazioni ne vuole di
/// piu'. Si cambia con `dots.secondi_per_compito`.
pub const SECONDI_PER_COMPITO: u64 = 1800;

/// La configurazione per un compito dei Dot: ogni CLI e Claude Code hanno
/// almeno `dots.secondi_per_compito`. Un tempo piu' lungo dell'utente resta
/// il suo. Le CLI di fabbrica che il file non nomina si scrivono intere: una
/// voce col solo tempo sostituirebbe la dichiarazione di fabbrica.
pub fn con_piu_tempo(cfg: &Value) -> Value {
    let secondi = cfg
        .pointer("/dots/secondi_per_compito")
        .and_then(Value::as_u64)
        .filter(|s| *s > 0)
        .unwrap_or(SECONDI_PER_COMPITO);
    let mut c = cfg.clone();
    if !c.is_object() {
        c = json!({});
    }
    let alza = |v: &mut Value| {
        if v.as_u64().filter(|t| *t > 0).unwrap_or(0) < secondi {
            *v = json!(secondi);
        }
    };
    if !c.get("brains").is_some_and(Value::is_object) {
        c["brains"] = json!({});
    }
    if !c["brains"].get("cli").is_some_and(Value::is_object) {
        c["brains"]["cli"] = json!({});
    }
    let nel_file: Vec<String> = c["brains"]["cli"]
        .as_object()
        .map(|o| o.keys().map(|k| k.trim().to_lowercase()).collect())
        .unwrap_or_default();
    if let Some(o) = nova_cervelli::cli::predefinite().as_object() {
        for (nome, spec) in o {
            if !nel_file.contains(&nome.to_lowercase()) {
                c["brains"]["cli"][nome] = spec.clone();
            }
        }
    }
    if let Some(o) = c["brains"]["cli"].as_object_mut() {
        for spec in o.values_mut() {
            if let Some(x) = spec.as_object_mut() {
                alza(x.entry("timeout").or_insert(Value::Null));
            }
        }
    }
    if let Some(b) = c["brains"].as_object_mut() {
        alza(b.entry("claude_timeout").or_insert(Value::Null));
    }
    c
}

pub(crate) fn conversazione_di(c: &d::Cartella, dot: &d::Dot, cfg: &Value) -> Sessione {
    c.conversazione()
        .and_then(|v| Sessione::ripresa(v.messaggi, &v.claude, v.deleghe))
        .map(|mut s| {
            s.rinfresca_la_data(&crate::agente::adesso_nel_prompt());
            s
        })
        .unwrap_or_else(|| {
            Sessione::nuova(&d::prompt(dot, &crate::agente::sistema(cfg)), Vec::new())
        })
}

/// Salva la conversazione dopo un turno. Se non si salva lo si scrive nel
/// log e si va avanti: il compito vale piu' del file.
pub(crate) fn salva(c: &d::Cartella, nome: &str, s: &Sessione) {
    let salvata = c.salva_conversazione(&d::Conversazione {
        messaggi: s.messaggi.clone(),
        claude: s.claude.clone(),
        deleghe: s.deleghe,
    });
    if let Err(e) = salvata {
        tracing::warn!(dot = nome, errore = %e, "conversazione non salvata");
    }
}

/// Il Dot risponde a una domanda nella sua conversazione, con i suoi file e
/// i suoi strumenti, a partire da `cervello` (D419): la usa il capo che,
/// prima di dare il voto, chiede invece di supporre. Non e' un compito: non
/// va in coda e non si giudica.
pub(crate) async fn rispondi(
    server: &Arc<Server>,
    c: &d::Cartella,
    nome: &str,
    compito: u64,
    testo: &str,
    cervello: &str,
    per: &str,
) -> Result<String, String> {
    let dot = c.dot()?;
    let cfg = con_piu_tempo(&nova_configurazione::dove::leggi());
    let mut s = conversazione_di(c, &dot, &cfg);
    let esecutore = EsecutoreDemone {
        server: server.clone(),
        chi: Chi::Dot(nome.to_string()),
        viste: None,
        sola_lettura: false,
    };
    let sessione = format!("dot:{nome}");
    let mut domanda = testo.to_string();
    for giro in 0..RISPOSTA_IN_TURNI {
        let r = crate::agente::turno_in(
            server, &cfg, &mut s, &domanda, &sessione, false, "", &esecutore, cervello,
        )
        .await;
        salva(c, nome, &s);
        let svolto = r.map_err(|e| e.to_string())?;
        let _ = c.diario(&json!({
            "quando": adesso(),
            "compito": compito,
            "tipo": "turno",
            "per": per,
            "giro": giro + 1,
            "esito": crate::agente::esito_di(&svolto.fine).0,
            "cervello": svolto.cervello,
            "strumenti": svolto.strumenti_usati,
            "secondi": (svolto.durata * 10.0).round() / 10.0,
        }));
        match svolto.fine {
            Fine::Risposto(t) => return Ok(t),
            Fine::PassiFiniti(_) => domanda = "Continua, e rispondi alla domanda.".into(),
            Fine::Fermato => return Err("fermato col «fermati» di Nova".into()),
            Fine::Rotto(e) => return Err(e),
        }
    }
    Err(format!("non ha risposto in {RISPOSTA_IN_TURNI} turni"))
}

/// In quanti turni il Dot risponde al capo.
const RISPOSTA_IN_TURNI: usize = 3;

/// Fa un compito e, se finisce bene, lo fa giudicare dal capo (D401). Una
/// consegna bocciata si rifa' un gradino piu' su, finche' passa o si arriva
/// in cima. Il compito parte dal cervello del Dot, se AR gliene ha dato uno
/// e per questo compito non ne ha scelto un altro. Chi non prende compiti
/// (l'Architetto) non si giudica, e un compito che aspetta i sottoposti si
/// giudica quando finisce davvero.
async fn lavora_e_giudica(
    server: &Arc<Server>,
    c: &d::Cartella,
    nome: &str,
    compito: &d::Compito,
    riprende: bool,
    aggiunta: &str,
) -> (d::Stato, String) {
    let dot = c.dot().ok();
    let mut per_lui = compito.clone();
    if per_lui.cervello.is_empty() {
        if let Some(x) = &dot {
            per_lui.cervello.clone_from(&x.cervello);
        }
    }
    let mut usato = String::new();
    let (mut stato, mut esito) =
        lavora(server, c, nome, &per_lui, riprende, aggiunta, &mut usato).await;
    (stato, esito) = finche_torna_la_quota(
        server, c, nome, &per_lui, riprende, aggiunta, &mut usato, stato, esito,
    )
    .await;
    // La CLI e' andata oltre il suo tempo (D410), o Claude Code si e' fermato
    // sul tetto dei turni (D433): il lavoro fatto e' sul disco, e il compito
    // si riprova una volta, dicendogli di riprendere. La conversazione del
    // Dot e' salvata con la sessione di Claude, e il turno dopo la riprende.
    // Il 24 ottobre il compito 3.15 di S0ex1 si e' fermato a 96 turni, e
    // l'inventario si sarebbe rifatto solo dopo la revisione della fase.
    let tetto = nova_guasti::cervelli::e_tetto_dei_turni(&esito);
    if stato == d::Stato::Fallito && (tetto || nova_cervelli::cli::e_tempo_scaduto(&esito)) {
        let _ = c.diario(&json!({
            "quando": adesso(), "compito": compito.id, "tipo": "riprova", "perche": esito,
        }));
        server
            .ctx
            .bus
            .emit("dot.riprova", json!({ "dot": nome, "id": compito.id, "perche": esito }));
        let mut ancora = per_lui.clone();
        ancora.testo.push_str(if tetto {
            d::DOPO_IL_TETTO
        } else {
            d::DOPO_IL_TEMPO
        });
        usato.clear();
        (stato, esito) = lavora(server, c, nome, &ancora, riprende, aggiunta, &mut usato).await;
        (stato, esito) = finche_torna_la_quota(
            server, c, nome, &ancora, riprende, aggiunta, &mut usato, stato, esito,
        )
        .await;
    }
    // Il motore e' guasto (D441): una CLI che si chiude senza scrivere
    // niente, o che va oltre il tempo anche alla riprova. Il compito sale al
    // gradino sopra, una volta, invece di fallire. Il 4 novembre `agy` si
    // chiudeva in 4 secondi, e il 5 andava oltre la mezz'ora: 4.2 e 4.5 di
    // S0ex1 sono falliti sul gradino «rapido» con «difficile» libero.
    if stato == d::Stato::Fallito && nova_cervelli::cli::motore_guasto(&esito) {
        let scala = crate::pagella::scala(&nova_configurazione::dove::leggi());
        let da = if usato.is_empty() {
            per_lui.cervello.clone()
        } else {
            usato.clone()
        };
        if let Some(su) = d::pagella::sopra(&da, &scala) {
            let _ = c.diario(&json!({
                "quando": adesso(), "compito": compito.id, "tipo": "sale_dopo_il_guasto",
                "da": da, "a": su, "perche": esito,
            }));
            server.ctx.bus.emit(
                "dot.rifatto",
                json!({ "dot": nome, "id": compito.id, "da": da, "a": su, "guasto": esito }),
            );
            per_lui.cervello.clone_from(&su);
            let mut su_testo = per_lui.clone();
            if nova_cervelli::cli::e_tempo_scaduto(&esito) {
                su_testo.testo.push_str(d::DOPO_IL_TEMPO);
            }
            let mut nuovo = String::new();
            (stato, esito) =
                lavora(server, c, nome, &su_testo, riprende, aggiunta, &mut nuovo).await;
            (stato, esito) = finche_torna_la_quota(
                server, c, nome, &su_testo, riprende, aggiunta, &mut nuovo, stato, esito,
            )
            .await;
            usato = if nuovo.is_empty() { su } else { nuovo };
        }
    }
    // La prova di un compito di codice (D445): la lancia il Dot, e NOVA
    // legge la riga che dice com'e' andata. Se non e' passata, o la consegna
    // non lo dice, il compito non e' fatto: si rifa' una volta sullo stesso
    // gradino, poi una volta dal gradino sopra; se non passa nemmeno li',
    // risulta non andato. Il ricercatore consegna un rapporto, e non ha
    // prove.
    let con_prova = d::prova::chiesta(&compito.testo).is_some()
        && dot
            .as_ref()
            .is_some_and(|x| x.mestiere == d::Mestiere::Generico);
    let mut rifatti_per_la_prova = 0;
    while con_prova {
        let perche = match stato {
            d::Stato::Fatto => {
                if c.compiti()
                    .iter()
                    .find(|x| x.id == compito.id)
                    .is_some_and(d::da_aspettare)
                {
                    break;
                }
                match d::prova::letta(&esito) {
                    d::prova::Esito::Passata => break,
                    altro => altro.perche(),
                }
            }
            // Un rifacimento per la prova che non e' andato: si sale lo
            // stesso, se c'e' ancora dove.
            d::Stato::Fallito
                if rifatti_per_la_prova > 0 && rifatti_per_la_prova < d::prova::RIFACIMENTI =>
            {
                format!("Il rifacimento non e' andato: {}", in_breve(&esito))
            }
            _ => break,
        };
        let da = if usato.is_empty() {
            per_lui.cervello.clone()
        } else {
            usato.clone()
        };
        let con = if rifatti_per_la_prova == 0 {
            Some(da.clone())
        } else if rifatti_per_la_prova < d::prova::RIFACIMENTI {
            d::pagella::sopra(
                &da,
                &crate::pagella::scala(&nova_configurazione::dove::leggi()),
            )
        } else {
            None
        };
        let Some(con) = con else {
            // Non c'e' piu' dove rifarlo: il compito non e' andato.
            if stato == d::Stato::Fatto {
                stato = d::Stato::Fallito;
                esito = d::prova::non_passata(&perche, &esito);
            }
            break;
        };
        rifatti_per_la_prova += 1;
        let _ = c.diario(&json!({
            "quando": adesso(), "compito": compito.id, "tipo": "prova_non_passata",
            "volta": rifatti_per_la_prova, "da": da, "a": con, "perche": perche,
        }));
        server.ctx.bus.emit(
            "dot.rifatto",
            json!({ "dot": nome, "id": compito.id, "da": da, "a": con, "prova": perche }),
        );
        per_lui.cervello.clone_from(&con);
        let mut ancora = per_lui.clone();
        ancora.testo = d::prova::rifai(&compito.testo, &perche);
        let mut nuovo = String::new();
        (stato, esito) = lavora(server, c, nome, &ancora, false, "", &mut nuovo).await;
        usato = if nuovo.is_empty() { con } else { nuovo };
    }
    let Some(dot) = dot.filter(|x| x.mestiere.prende_compiti()) else {
        return (stato, esito);
    };
    let mut rifatto = false;
    while stato == d::Stato::Fatto {
        if c.compiti().iter().find(|x| x.id == compito.id).is_some_and(d::da_aspettare) {
            break;
        }
        let Some(g) =
            crate::pagella::giudica(server, c, &dot, compito, &esito, &usato, rifatto).await
        else {
            break;
        };
        if !g.bocciato() {
            break;
        }
        let scala = crate::pagella::scala(&nova_configurazione::dove::leggi());
        let Some(su) = d::pagella::sopra(&usato, &scala) else {
            break;
        };
        let _ = c.diario(&json!({
            "quando": adesso(), "compito": compito.id, "tipo": "rifatto", "da": usato, "a": su,
        }));
        server.ctx.bus.emit(
            "dot.rifatto",
            json!({ "dot": nome, "id": compito.id, "da": usato, "a": su, "voto": g.voto }),
        );
        per_lui.cervello.clone_from(&su);
        per_lui.testo = d::pagella::rifai(&compito.testo, &g);
        rifatto = true;
        // La consegna di prima, se il gradino sopra non ne fa una (D442).
        let prima = (esito.clone(), usato.clone());
        let mut nuovo = String::new();
        (stato, esito) = lavora(server, c, nome, &per_lui, false, "", &mut nuovo).await;
        // Il gradino sopra e' andato oltre il tempo: si riprova una volta,
        // dal disco, come un compito (D410).
        if stato == d::Stato::Fallito && nova_cervelli::cli::e_tempo_scaduto(&esito) {
            let _ = c.diario(&json!({
                "quando": adesso(), "compito": compito.id, "tipo": "riprova", "perche": esito,
            }));
            let mut ancora = per_lui.clone();
            ancora.testo.push_str(d::DOPO_IL_TEMPO);
            nuovo.clear();
            (stato, esito) = lavora(server, c, nome, &ancora, false, "", &mut nuovo).await;
        }
        // Rifatto, ma la prova non passa piu' (D445): non e' andato, e resta
        // la consegna di prima, che la prova l'aveva passata.
        if con_prova && stato == d::Stato::Fatto {
            let letta = d::prova::letta(&esito);
            if letta != d::prova::Esito::Passata {
                stato = d::Stato::Fallito;
                esito = d::prova::non_passata(&letta.perche(), &esito);
            }
        }
        // Il rifacimento non e' andato (D442): resta la consegna di prima,
        // bocciata ma fatta, e la revisione della fase la vede col suo voto.
        // Il 5 novembre 4.4 di S0ex1 aveva consegnato con «rapido» (voto 5),
        // Claude Code e' andato oltre la mezz'ora a rifarlo, e il compito e'
        // risultato fallito, senza consegna.
        if stato == d::Stato::Fallito {
            let _ = c.diario(&json!({
                "quando": adesso(), "compito": compito.id, "tipo": "rifatto_non_andato",
                "da": su, "perche": esito, "resta": prima.1,
            }));
            stato = d::Stato::Fatto;
            esito = format!("{}{}", prima.0, d::pagella::RIFATTO_NON_ANDATO);
            break;
        }
        usato = if nuovo.is_empty() { su } else { nuovo };
    }
    (stato, esito)
}

/// Oltre quanto una quota finita non si aspetta (D414): un fornitore che
/// dice «fra sei giorni» non e' un'attesa, e il compito va com'e' andato.
pub const ATTESA_MASSIMA_S: i64 = 6 * 3600;

/// Quanto si aspetta in piu' dell'ora detta dal fornitore: il suo orologio
/// non e' il nostro.
pub const MARGINE_QUOTA_S: i64 = 15;

/// Quante volte un compito aspetta la quota prima di andare com'e' andato.
pub const ATTESE_DELLA_QUOTA: usize = 3;

/// Un compito che ha trovato la quota finita (D414) aspetta che torni e si
/// rifa', invece di risultare fallito.
///
/// Il 13 ottobre la quota di Antigravity e' finita alle 18:28: i compiti dei
/// Dot che lo usano sono falliti tutti nello stesso minuto, la fase e'
/// risultata non fatta, e l'Architetto ha rifatto il piano su Claude per
/// riaffidare compiti che sarebbero falliti di nuovo. Adesso il compito
/// resta in corso: l'APM non vede niente di fallito e non chiede un piano,
/// e a Nova lo si dice una volta per motore.
#[allow(clippy::too_many_arguments)]
async fn finche_torna_la_quota(
    server: &Arc<Server>,
    c: &d::Cartella,
    nome: &str,
    compito: &d::Compito,
    riprende: bool,
    aggiunta: &str,
    usato: &mut String,
    mut stato: d::Stato,
    mut esito: String,
) -> (d::Stato, String) {
    let mut volte = 0;
    while stato == d::Stato::Fallito && volte < ATTESE_DELLA_QUOTA {
        let Some((chi, secondi)) =
            nova_cervelli::cli::attesa_quota(&esito, crate::mondo::QUOTA_CLAUDE_S)
        else {
            break;
        };
        if secondi > ATTESA_MASSIMA_S {
            break;
        }
        volte += 1;
        let attesa = secondi.max(0) + MARGINE_QUOTA_S;
        let fino = nova_platform::orologio::adesso() + attesa;
        let ora = ora_di(fino);
        let _ = c.diario(&json!({
            "quando": adesso(), "compito": compito.id, "tipo": "aspetta_quota",
            "motore": chi, "fino_a": ora, "secondi": attesa,
        }));
        server.ctx.bus.emit(
            "dot.aspetta_quota",
            json!({ "dot": nome, "id": compito.id, "motore": chi, "fino_a": ora }),
        );
        avvisa_della_quota(server, &chi, fino, &ora);
        tokio::time::sleep(std::time::Duration::from_secs(attesa as u64)).await;
        usato.clear();
        (stato, esito) = lavora(server, c, nome, compito, riprende, aggiunta, usato).await;
    }
    (stato, esito)
}

/// L'ora, `HH:MM`, di un istante in secondi dall'epoca, nel fuso del PC.
fn ora_di(istante: i64) -> String {
    let iso = nova_calendario::da_istante(istante, nova_platform::fuso_secondi(istante)).iso();
    iso.get(11..16).unwrap_or(&iso).to_string()
}

/// Lo dice a Nova, a nome del custode, la prima volta che quel motore finisce
/// la quota fino a quell'ora: i Dot che lo trovano dopo non lo ripetono.
fn avvisa_della_quota(server: &Arc<Server>, chi: &str, fino: i64, ora: &str) {
    {
        let mut q = server.dots.quote.lock().unwrap_or_else(|e| e.into_inner());
        if q.get(chi).is_some_and(|&gia| gia > nova_platform::orologio::adesso()) {
            return;
        }
        q.insert(chi.to_string(), fino);
    }
    if let Err(e) = scrivi(
        server,
        nova_dot::custode::NOME_CUSTODE,
        d::DA_NOVA,
        &d::quota_finita_a_nova(chi, ora),
    ) {
        tracing::warn!(errore = %e, "l'avviso della quota non arriva in chat");
    }
}

/// Fa un compito: i turni nella conversazione del Dot, finche' il modello
/// risponde o finiscono i turni concessi. In `usato` lascia il cervello che
/// ha risposto per ultimo: quello che il capo giudica (D401).
///
/// `riprende`: e' un compito in attesa i cui sottoposti hanno consegnato, e
/// comincia con i loro esiti. `aggiunta` va in coda alla prima domanda: la
/// squadra e la posta (D388).
async fn lavora(
    server: &Arc<Server>,
    c: &d::Cartella,
    nome: &str,
    compito: &d::Compito,
    riprende: bool,
    aggiunta: &str,
    usato: &mut String,
) -> (d::Stato, String) {
    let dot = match c.dot() {
        Ok(x) => x,
        Err(e) => return (d::Stato::Fallito, e),
    };
    if dot.mestiere == d::Mestiere::Architetto {
        // L'Architetto fa piani (D400): la richiesta sta nel testo del
        // compito, e non ha ne' squadra ne' posta.
        return crate::architetto::lavora(server, c, &dot, compito).await;
    }
    if dot.mestiere == d::Mestiere::Ricercatore {
        // Il ricercatore fa il piano dal testo del compito: gli esiti dei
        // sottoposti e la posta entrano li'.
        let mut per_lui = compito.clone();
        let base = if riprende { d::ripresa(compito) } else { compito.testo.clone() };
        per_lui.testo = format!("{base}{aggiunta}");
        return crate::ricercatore::lavora(server, c, &dot, &per_lui, usato).await;
    }
    let cfg = con_piu_tempo(&nova_configurazione::dove::leggi());
    let mut s = conversazione_di(c, &dot, &cfg);
    let esecutore = EsecutoreDemone {
        server: server.clone(),
        chi: Chi::Dot(nome.to_string()),
        viste: None,
        sola_lettura: false,
    };
    let sessione = format!("dot:{nome}");
    // Le domande del Dot mentre lavora (D419): un turno che chiede non e' la
    // consegna, e il turno dopo comincia con le risposte.
    let mut conto = crate::domande::Conto::default();
    let mut seguito: Option<String> = None;
    // I turni con cui riprende dopo le risposte, dopo aver risposto a un
    // collega o dopo aver aspettato la scheda video non si contano.
    for giro in 0..d::TURNI_PER_COMPITO + crate::domande::Conto::MASSIMO_FUORI {
        if giro - conto.fuori.min(giro) >= d::TURNI_PER_COMPITO {
            break;
        }
        let testo = if let Some(t) = seguito.take() {
            t
        } else if giro > 0 {
            d::continua(compito)
        } else if riprende {
            format!("{}{aggiunta}", d::ripresa(compito))
        } else if compito.riprese > 0 {
            format!("{}{}{aggiunta}", d::domanda(compito), d::RIPRESO)
        } else {
            format!("{}{aggiunta}", d::domanda(compito))
        };
        // Dal secondo turno, la posta arrivata intanto (D420): quella di
        // prima e' gia' nella prima domanda.
        let testo = if giro > 0 {
            crate::domande::con_la_posta_arrivata(server, c, nome, compito.id, testo)
        } else {
            testo
        };
        // Il cervello di AR, se l'ha scelto lui (D397): da li' parte ogni
        // turno del compito.
        let r = crate::agente::turno_in(
            server,
            &cfg,
            &mut s,
            &testo,
            &sessione,
            false,
            "",
            &esecutore,
            &compito.cervello,
        )
        .await;
        salva(c, nome, &s);
        let svolto = match r {
            Ok(x) => x,
            Err(e) => return (d::Stato::Fallito, e.to_string()),
        };
        if !svolto.cervello.is_empty() {
            usato.clone_from(&svolto.cervello);
        }
        let _ = c.diario(&json!({
            "quando": adesso(),
            "compito": compito.id,
            "tipo": "turno",
            "giro": giro + 1,
            "esito": crate::agente::esito_di(&svolto.fine).0,
            "gradino": svolto.gradino,
            "cervello": svolto.cervello,
            "strumenti": svolto.strumenti_usati,
            "secondi": (svolto.durata * 10.0).round() / 10.0,
        }));
        match svolto.fine {
            Fine::Risposto(t) => {
                match crate::domande::dopo_il_turno(server, c, nome, compito, &t, &mut conto).await
                {
                    crate::domande::Dopo::Consegna(t) => return (d::Stato::Fatto, t),
                    crate::domande::Dopo::Riprendi(t) => seguito = Some(t),
                }
            }
            Fine::PassiFiniti(_) => continue,
            Fine::Fermato => return (d::Stato::Fermato, "fermato col «fermati» di Nova".into()),
            Fine::Rotto(e) => return (d::Stato::Fallito, e),
        }
    }
    (
        d::Stato::Fallito,
        format!("non ha finito in {} turni", d::TURNI_PER_COMPITO),
    )
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Un compito dei Dot ha almeno mezz'ora per CLI e Claude Code (D410),
    /// e un tempo piu' lungo dell'utente resta il suo.
    #[test]
    fn un_compito_ha_piu_tempo_della_chat() {
        let cfg = json!({
            "brains": {
                "claude_timeout": 900,
                "cli": {
                    "antigravity": { "binary": "agy", "timeout": 600 },
                    "lunga": { "binary": "l", "timeout": 7200 },
                    "codex": null
                }
            }
        });
        let c = con_piu_tempo(&cfg);
        assert_eq!(c["brains"]["claude_timeout"], 1800);
        assert_eq!(c["brains"]["cli"]["antigravity"], json!({ "binary": "agy", "timeout": 1800 }));
        assert_eq!(c["brains"]["cli"]["lunga"]["timeout"], 7200, "il tempo dell'utente, se e' di piu'");
        assert!(c["brains"]["cli"]["codex"].is_null(), "tolta apposta: resta tolta");
        // Le CLI di fabbrica che il file non nomina arrivano intere, col tempo.
        let fabbrica = nova_cervelli::cli::predefinite();
        for (nome, spec) in fabbrica.as_object().unwrap() {
            if nome == "antigravity" || nome == "codex" {
                continue;
            }
            assert_eq!(c["brains"]["cli"][nome]["binary"], spec["binary"], "{nome}");
            assert_eq!(c["brains"]["cli"][nome]["timeout"], 1800, "{nome}");
        }
        let mia = con_piu_tempo(&json!({ "dots": { "secondi_per_compito": 3 } }));
        assert_eq!(mia["brains"]["claude_timeout"], 3, "dots.secondi_per_compito comanda");
        assert_eq!(con_piu_tempo(&json!(null))["brains"]["claude_timeout"], SECONDI_PER_COMPITO);
        assert_eq!(cfg["brains"]["claude_timeout"], 900, "la configurazione di NOVA non cambia");
    }

    /// La consegna si dice a voce solo con la voce accesa, con un motore, e
    /// senza una conversazione dal vivo in corso (D387).
    #[test]
    fn la_consegna_si_dice_a_voce_solo_quando_si_puo() {
        let accesa = json!({ "voice": { "enabled": true } });
        assert!(si_dice_a_voce(&accesa, false), "di serie il motore e' quello locale");
        assert!(!si_dice_a_voce(&accesa, true), "con Gemini Live in corso si scrive e basta");
        assert!(!si_dice_a_voce(&json!({ "voice": { "enabled": false } }), false));
        assert!(!si_dice_a_voce(&json!({}), false), "di serie la voce e' spenta");
        let muta = json!({ "voice": { "enabled": true, "tts_engine": "none" } });
        assert!(!si_dice_a_voce(&muta, false));
        let cloud = json!({ "voice": { "enabled": true, "tts_engine": "elevenlabs" } });
        assert!(si_dice_a_voce(&cloud, false));
    }
}
