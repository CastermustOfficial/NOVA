//! Il mondo vero del turno: cervelli veri, strumenti veri.
//!
//! [`nova_ciclo`] decide *quando* si fa cosa e non fa niente; qui c'e' il
//! braccio. Sono due file separati per la stessa ragione per cui
//! `modello.rs` e' separato da `nova_modelli::avvio`: le regole si provano
//! contro una finzione, e cio' che tocca il mondo resta sottile abbastanza
//! da poterlo leggere tutto in una volta.
//!
//! Anche qui dentro c'e' una cucitura, [`Esecutore`], e non e' pigrizia. Le
//! capacita' vere vogliono un [`Ctx`] — bus, politiche, configurazione,
//! supervisore — e costruirlo per provare *come si scrive un messaggio in
//! conversazione* vorrebbe dire non provarlo. La forma della trascrizione e'
//! la cosa piu' facile da sbagliare di tutto questo file: un messaggio `tool`
//! senza il suo `tool_calls` e le API la rifiutano, e il turno muore.

use crate::sessione::Sessione;
use async_trait::async_trait;
use nova_ciclo::{Andata, Chiamata, Mondo, Risposta};
use serde_json::{json, Value};

use nova_cervelli::rete::{chiedi, Trasporto};

/// Chi esegue davvero una chiamata.
#[async_trait]
pub trait Esecutore: Send + Sync {
    async fn esegui(&self, nome: &str, argomenti: Value) -> Result<Value, String>;
    /// Se la chiamata si puo' fare. `Err` porta il testo che il modello
    /// legge al posto del risultato: la persona ha detto di no, o non ha
    /// risposto. Chi non chiede niente a nessuno — i mondi finti — non lo
    /// scrive.
    async fn permesso(&self, _nome: &str, _argomenti: &Value) -> Result<(), String> {
        Ok(())
    }
}

/// Un gradino della scala: come si chiama, e **come** ci si parla.
///
/// Non e' una struttura con dentro un campo «tipo»: sono due varianti, e la
/// differenza e' che con due varianti un gradino sbagliato **non si scrive**.
/// La scala mescola due mondi (D219) — a meta' si manda un corpo HTTP,
/// all'altra meta' si lancia un processo — e con un campo `base_url` sempre
/// presente costruire un gradino per «claude» con dentro un indirizzo
/// inventato e' un attimo. Si scopre due fallimenti dopo, mentre l'utente
/// aspetta, ed e' il momento peggiore.
#[derive(Debug, Clone)]
pub enum Gradino {
    /// Ci si parla in HTTP: `locale` e `api`.
    Indirizzo {
        nome: String,
        base_url: String,
        modello: String,
        intestazioni: Vec<(String, String)>,
        in_casa: bool,
    },
    /// Si lancia un processo: una CLI dichiarata in `brains.cli`.
    ///
    /// Si porta dietro **come si lancia**, non solo il nome: il nome da solo
    /// non basta a sapere che programma e', e andarlo a ripescare nella
    /// configurazione al momento di lanciarlo vorrebbe dire rileggerla a
    /// meta' turno, quando l'utente puo' averla gia' cambiata.
    Cli {
        nome: String,
        come: Box<nova_cervelli::cli::Dichiarata>,
    },
    /// Claude Code: un processo anche lui, ma con sessioni, permessi e MCP.
    ///
    /// Non e' una CLI qualunque, e trattarlo come tale darebbe un Claude
    /// senza gli strumenti di NOVA e senza il filo della conversazione: una
    /// risposta peggiore con la faccia di quella giusta. Porta con se' la
    /// sua dichiarazione e il collegamento che gli prepara il demone.
    Claude { nome: String, come: Box<Claude> },
}

/// Come si lancia Claude Code in questo turno.
///
/// Due meta' con due origini diverse. `d` viene dalla configurazione ed e'
/// pura: si legge senza toccare niente. Il resto viene **dal mondo** — dove
/// sta il vault, quale file di collegamento MCP si e' scritto, quale
/// sportello dei permessi c'e' — e lo mette il demone prima del turno (vedi
/// [`collega_claude`]). Finche' non l'ha messo, `mcp_config` e' vuoto e
/// Claude parte senza strumenti di NOVA, che e' un modo di funzionare, non
/// un guasto.
#[derive(Debug, Clone, Default)]
pub struct Claude {
    pub d: nova_cervelli::claude::Dichiarato,
    pub vault: String,
    pub mcp_config: String,
    pub sportello: String,
    /// Come si chiama il file del prompt di sistema; vuoto, quello di sempre.
    ///
    /// Una delega non scrive sul file del turno: una delega puo' partire
    /// mentre un turno sta aprendo la sua sessione, e un Claude che legge il
    /// prompt di un altro risponde con le istruzioni sbagliate senza dirlo.
    pub file_prompt: String,
}

/// Cio' che un gradino si porta dietro oltre a indirizzo e modello.
pub enum Come<'a> {
    Niente,
    Cli(&'a nova_cervelli::cli::Dichiarata),
    Claude(&'a Claude),
}

/// Mette il collegamento del mondo sui gradini che sono Claude Code.
///
/// Si fa ad ogni turno, come si rileggono i gradini: il file di
/// collegamento si riscrive se l'utente ha cambiato il vault.
pub fn collega_claude(gradini: &mut [Gradino], vault: &str, mcp_config: &str, sportello: &str) {
    for g in gradini.iter_mut() {
        if let Gradino::Claude { come, .. } = g {
            come.vault = vault.to_string();
            come.mcp_config = mcp_config.to_string();
            come.sportello = sportello.to_string();
        }
    }
}

impl Gradino {
    /// I dati per parlarci, se e' di quelli a cui si manda un corpo.
    ///
    /// Serve a chi deve fare **una domanda sola** — ricostruire una
    /// procedura, estrarre un fatto — senza costruire un turno intero.
    pub fn indirizzo(&self) -> Option<(&str, &str, &[(String, String)], bool)> {
        match self {
            Gradino::Indirizzo {
                base_url,
                modello,
                intestazioni,
                in_casa,
                ..
            } => Some((base_url, modello, intestazioni, *in_casa)),
            _ => None,
        }
    }

    pub fn nome(&self) -> &str {
        match self {
            Gradino::Indirizzo { nome, .. } => nome,
            Gradino::Cli { nome, .. } => nome,
            Gradino::Claude { nome, .. } => nome,
        }
    }

    /// Costruisce il gradino giusto per quella specie.
    ///
    /// L'indirizzo e il modello si passano lo stesso per tutte e quattro,
    /// perche' chi legge la configurazione ce li ha in mano comunque: qui si
    /// decide se **contano**. Per un processo non contano, e buttarli via e'
    /// meglio che tenerli e lasciar credere che servano a qualcosa.
    ///
    /// Una CLI senza dichiarazione non e' un errore da fermare qui: e' una
    /// CLI che si chiama come il suo binario. Capita a chi toglie la voce da
    /// `brains.cli` e si dimentica il gradino che la usava, e provare a
    /// lanciare `gemini` e' piu' onesto che far sparire il gradino.
    pub fn nuovo(
        nome: &str,
        specie: nova_scala::Specie,
        base_url: &str,
        modello: &str,
        intestazioni: Vec<(String, String)>,
        in_casa: bool,
        come: Come,
    ) -> Gradino {
        match specie {
            nova_scala::Specie::Locale | nova_scala::Specie::Api => Gradino::Indirizzo {
                nome: nome.to_string(),
                base_url: base_url.to_string(),
                modello: modello.to_string(),
                intestazioni,
                in_casa,
            },
            nova_scala::Specie::Claude => Gradino::Claude {
                nome: nome.to_string(),
                come: Box::new(match come {
                    Come::Claude(c) => c.clone(),
                    // Senza dichiarazione valgono i ripieghi della
                    // configurazione: e' il Claude che parte senza aver
                    // scritto niente, cioe' quello di tutti.
                    _ => Claude {
                        d: nova_cervelli::claude::dichiarato(&Value::Null),
                        ..Default::default()
                    },
                }),
            },
            nova_scala::Specie::Cli => Gradino::Cli {
                nome: nome.to_string(),
                come: Box::new(match come {
                    Come::Cli(d) => d.clone(),
                    _ => nova_cervelli::cli::dichiarata(nome, &Value::Null),
                }),
            },
        }
    }
}

/// Entro quanto deve stare la conversazione.
///
/// I tre numeri di `nova_contesto::taglia` messi insieme, perche' viaggiano
/// sempre insieme e perche' passarne tre sciolti a una funzione e' il modo
/// piu' facile di scambiarne due.
#[derive(Debug, Clone, Copy)]
pub struct Misure {
    pub tetto: usize,
    pub fondo: usize,
    /// Zero vuol dire «non lo so»: vale solo il taglio a numero di righe.
    pub disponibili: u32,
}

impl Default for Misure {
    fn default() -> Misure {
        Misure {
            tetto: nova_contesto::TETTO_MESSAGGI,
            fondo: nova_contesto::FONDO_MESSAGGI,
            disponibili: 0,
        }
    }
}

/// Dove si va a parlare, per chi un indirizzo ce l'ha.
///
/// La configurazione della scala (`nova_scala::Configurazione`) dice **chi**
/// sono i gradini e in che ordine; non dice dove stanno, perche' quella e'
/// un'altra parte del file di configurazione e cambia per ragioni sue. Qui
/// si mettono insieme le due meta'.
///
/// La chiave arriva gia' risolta: leggere l'ambiente e' un mestiere di chi
/// carica la configurazione, e una funzione pura che va a guardare
/// `OPENAI_API_KEY` da sola non si prova.
pub struct Recapiti {
    /// L'indirizzo del modello in casa.
    pub locale_url: String,
    /// Il nome che il server di casa vuole sentirsi dire.
    pub locale_modello: String,
    /// L'indirizzo del fornitore esterno.
    pub api_url: String,
    pub api_modello: String,
    /// Gia' letta dall'ambiente se nel file non c'era.
    pub api_chiave: String,
    /// Le CLI dichiarate in `brains.cli`. Servono a due cose in un colpo:
    /// riconoscere che un gradino e' un processo e non un indirizzo, e
    /// sapere **come si lancia**.
    pub cli: Vec<nova_cervelli::cli::Dichiarata>,
    /// Come la configurazione dice di lanciare Claude Code.
    pub claude: nova_cervelli::claude::Dichiarato,
}

impl Recapiti {
    /// I nomi delle CLI dichiarate, per chi deve solo riconoscerli.
    pub fn nomi_cli(&self) -> Vec<String> {
        self.cli.iter().map(|c| c.nome.clone()).collect()
    }

    /// La dichiarazione che si chiama cosi', **senza guardare le maiuscole**.
    ///
    /// Da tutte e due le parti, come in `nova_scala::specie_di`: una CLI
    /// scritta a mano nel file come «Gemini» e un gradino che dice `gemini`
    /// sono la stessa cosa. Cercarla con un confronto secco vorrebbe dire
    /// riconoscerla come processo e poi non saperla lanciare.
    pub fn cli_di(&self, brain: &str) -> Option<&nova_cervelli::cli::Dichiarata> {
        let n = brain.trim().to_lowercase();
        self.cli.iter().find(|c| c.nome.trim().to_lowercase() == n)
    }
}

/// La scala vera, dalla configurazione.
///
/// Tre cose che sembrano dettagli e non lo sono.
///
/// **L'ordine lo decide `nova_scala::scala`**, non l'ordine in cui i gradini
/// stanno scritti: basta che un programma riordini le chiavi del file -
/// e il pannello lo faceva - perche' «standard» finisca dopo «difficile» e
/// non ci sia piu' niente sopra a cui salire.
///
/// **Con `solo_locale` restano solo i gradini che lo dichiarano.** Non e' un
/// filtro di comodo: e' la promessa che niente esce dal PC, e va mantenuta
/// qui, dove la scala si costruisce, non piu' avanti dove qualcuno potrebbe
/// dimenticarsi di chiederlo.
///
/// **Non torna mai una scala vuota.** Se la configurazione non lascia in
/// piedi niente, resta il modello di casa: una scala vuota non e' una scala
/// corta, e' un turno che non puo' cominciare.
pub fn scala_vera(cfg: &nova_scala::Configurazione, r: &Recapiti) -> Vec<Gradino> {
    let mut fuori: Vec<Gradino> = Vec::new();
    let nomi = r.nomi_cli();
    for nome in nova_scala::scala(cfg) {
        let Some(t) = cfg.gradino(&nome) else {
            continue;
        };
        if cfg.solo_locale && !t.locale {
            continue;
        }
        let specie = nova_scala::specie_di(&t.brain, &nomi);
        let (url, modello_di_scorta, chiave) = match specie {
            nova_scala::Specie::Api => (&r.api_url, &r.api_modello, r.api_chiave.as_str()),
            _ => (&r.locale_url, &r.locale_modello, ""),
        };
        // Il modello scritto sul gradino vince su quello di scorta: e' il
        // posto in cui l'utente lo dice, e dirlo li' deve servire a qualcosa.
        let modello = if t.model.trim().is_empty() {
            modello_di_scorta
        } else {
            &t.model
        };
        // Per una CLI il modello di scorta e' quello **suo**, non quello di
        // casa: passare il nome del GGUF locale a `gemini` non e' un ripiego,
        // e' una riga di comando che chiede un modello che non esiste.
        let come = r.cli_di(&t.brain).map(|d| {
            let mut d = d.clone();
            if !t.model.trim().is_empty() {
                d.modello = t.model.trim().to_string();
            }
            d
        });
        // Per Claude Code il modello di scorta e' quello di `claude_model`,
        // e quello scritto sul gradino vince — come fa il Python con
        // `model_override`.
        let claude = Claude {
            d: {
                let mut d = r.claude.clone();
                if !t.model.trim().is_empty() {
                    d.modello = t.model.trim().to_string();
                }
                d
            },
            ..Default::default()
        };
        fuori.push(Gradino::nuovo(
            &t.nome,
            specie,
            url,
            modello,
            nova_cervelli::openai::intestazioni(chiave),
            nova_scala::e_in_casa(url),
            match (specie, come.as_ref()) {
                (nova_scala::Specie::Claude, _) => Come::Claude(&claude),
                (_, Some(d)) => Come::Cli(d),
                _ => Come::Niente,
            },
        ));
    }
    if fuori.is_empty() {
        fuori.push(Gradino::nuovo(
            "locale",
            nova_scala::Specie::Locale,
            &r.locale_url,
            if r.locale_modello.is_empty() {
                nova_cervelli::openai::MODELLO_PREDEFINITO
            } else {
                &r.locale_modello
            },
            nova_cervelli::openai::intestazioni(""),
            nova_scala::e_in_casa(&r.locale_url),
            Come::Niente,
        ));
    }
    fuori
}

/// Il mondo vero, per la durata di **un turno**.
///
/// Cio' che vive piu' a lungo di un turno - la conversazione, la scala dei
/// cervelli, il conto delle deleghe - sta nella [`Sessione`], e qui si
/// prende in prestito. Il resto e' di questo turno e muore con lui: su quale
/// gradino si e' arrivati, e cosa si e' consegnato all'utente.
pub struct MondoVero<'a> {
    pub trasporto: &'a (dyn Trasporto + Sync),
    pub esecutore: &'a dyn Esecutore,
    /// La conversazione e tutto cio' che le sopravvive.
    pub sessione: &'a mut Sessione,
    /// Su quale gradino si e' arrivati **in questo turno**. Si riparte
    /// sempre dal primo: essere saliti per una domanda difficile non deve
    /// mandare fuori casa anche quelle facili che vengono dopo.
    pub gradino: usize,
    /// Gli schemi degli strumenti, gia' pronti da mandare.
    pub strumenti: Vec<Value>,
    /// Cio' che e' stato consegnato all'utente in questo turno, in ordine.
    pub consegnato: Vec<String>,
    /// Cosa si sa dell'ultima domanda oltre alla risposta.
    pub ultima: Ultima,
}

/// Cosa si sa dell'ultima domanda a un cervello, oltre alla risposta.
///
/// Il giro del turno ha bisogno di una frase; la delega ha bisogno di sapere
/// se era la **quota** — che vuol dire mettere in pausa quel gradino e
/// ripiegare su un altro fornitore — e quanto e' costata. Sono due cose che
/// la frase perdeva.
#[derive(Debug, Clone, Default)]
pub struct Ultima {
    /// Quota finita: fra quanti secondi riprovare.
    pub quota: Option<i64>,
    /// Quanto e' costata, se il cervello lo dice (Claude Code lo dice).
    pub costo_usd: f64,
}

impl<'a> MondoVero<'a> {
    /// Il gradino su cui si sta.
    ///
    /// Torna `None` su una scala vuota, e non e' pignoleria: la versione di
    /// prima faceva `len() - 1` su un vettore che puo' essere vuoto, cioe'
    /// un panico al primo turno di chi ha configurato male i cervelli. Un
    /// panico non e' un messaggio d'errore: e' NOVA che sparisce.
    fn ora(&self) -> Option<&Gradino> {
        let gradini = &self.sessione.gradini;
        gradini.get(self.gradino.min(gradini.len().saturating_sub(1)))
    }

    /// I dati del gradino corrente, se e' di quelli a cui si manda un corpo.
    fn indirizzo_ora(&self) -> Option<(&str, &str, &str, &[(String, String)], bool)> {
        match self.ora()? {
            Gradino::Indirizzo {
                nome,
                base_url,
                modello,
                intestazioni,
                in_casa,
            } => Some((nome, base_url, modello, intestazioni, *in_casa)),
            _ => None,
        }
    }

    /// Il corpo della richiesta.
    ///
    /// Gli strumenti si mandano **solo se ce ne sono**: una lista vuota non
    /// e' «nessuno strumento», e' un campo in piu' che qualche fornitore
    /// rifiuta.
    fn corpo(&self, modello: &str) -> Value {
        let mut c = json!({
            "model": modello,
            "messages": self.sessione.messaggi,
        });
        if !self.strumenti.is_empty() {
            c["tools"] = Value::Array(self.strumenti.clone());
            c["tool_choice"] = json!("auto");
        }
        c
    }

    /// Accorcia la conversazione se non ci sta, tenendo tutto il resto.
    ///
    /// Di un messaggio `nova_contesto` guarda solo ruolo e testo - e' scritto
    /// nel suo `Messaggio`, ed e' il motivo per cui «non lo legge e non lo
    /// puo' rovinare». Ma di un messaggio che **resta** qui si tiene tutto:
    /// le chiamate a strumenti, gli identificativi, i campi che il fornitore
    /// si aspetta di rivedere. Un `tool_call_id` perso e' una trascrizione
    /// che l'API rifiuta, e l'utente legge un errore di formato per una
    /// conversazione che era solo lunga.
    ///
    /// Rimetterli al loro posto si puo' perche' `taglia` toglie **solo dalla
    /// testa della coda**: quel che torna e' sempre la prima riga piu' un
    /// pezzo finale intero, mai un buco in mezzo. Quindi la riga i-esima di
    /// cio' che resta e' la `partiti - (rimasti - 1) + i` di prima. Il
    /// `Resoconto` da' tutti e due i numeri, e i ruoli si controllano lo
    /// stesso: se un giorno quella forma cambiasse, si vedrebbe qui e subito
    /// invece che in una trascrizione rifiutata.
    /// La conversazione come la vedono i cervelli: solo ruolo e testo.
    ///
    /// Di un messaggio con dentro delle chiamate a strumenti resta il
    /// contenuto, che puo' essere vuoto. E' giusto cosi': a chi legge questa
    /// forma — la finestra, il prompt di una CLI — un `tool_call_id` non
    /// dice niente, e quel che conta e' che le righe restino **quelle**, nel
    /// loro ordine.
    fn righe(&self) -> Vec<nova_contesto::Messaggio> {
        self.sessione
            .messaggi
            .iter()
            .map(|m| nova_contesto::Messaggio {
                ruolo: m
                    .get("role")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
                contenuto: m
                    .get("content")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_string(),
            })
            .collect()
    }

    pub fn taglia(&mut self) {
        let righe = self.righe();
        let (rimasti, conto) = nova_contesto::taglia(
            &righe,
            self.sessione.misure.tetto,
            self.sessione.misure.fondo,
            self.sessione.misure.disponibili,
        );
        if conto.rimasti == conto.partiti && conto.accorciati.is_empty() {
            return; // niente da fare: e' il caso normale, e non deve costare
        }
        let quanti_di_coda = rimasti.len().saturating_sub(1);
        let da = self.sessione.messaggi.len() - quanti_di_coda;
        let vecchi = std::mem::take(&mut self.sessione.messaggi);
        let mut fuori = Vec::with_capacity(rimasti.len());
        for (i, nuovo) in rimasti.iter().enumerate() {
            let quale = if i == 0 { 0 } else { da + i - 1 };
            let mut m = vecchi[quale].clone();
            debug_assert_eq!(
                m.get("role").and_then(Value::as_str).unwrap_or(""),
                nuovo.ruolo,
                "il taglio non e' piu' testa piu' coda: la riga {quale} non e' quella tornata",
            );
            if m.get("content").and_then(Value::as_str) != Some(nuovo.contenuto.as_str()) {
                m["content"] = Value::String(nuovo.contenuto.clone());
            }
            fuori.push(m);
        }
        // La CLI accesa (D462) conta i messaggi che ha visto: se dalla testa
        // ne sono usciti, il suo conto scende con loro.
        let tolti = vecchi.len().saturating_sub(fuori.len());
        if let Some(a) = self.sessione.accesa.as_mut() {
            a.visti = a.visti.saturating_sub(tolti).max(1);
        }
        self.sessione.messaggi = fuori;
    }

    /// Un giro con un cervello che sta dietro a un indirizzo.
    async fn a_un_indirizzo(&mut self) -> Result<Risposta, String> {
        let Some((nome, base_url, modello, intestazioni, in_casa)) = self.indirizzo_ora() else {
            return Err("questo gradino non e' un indirizzo".to_string());
        };
        let (nome, base_url, modello) =
            (nome.to_string(), base_url.to_string(), modello.to_string());
        let intestazioni = intestazioni.to_vec();
        // Si taglia **prima** di chiedere, non dopo aver ricevuto un rifiuto:
        // «exceeds the available context size» e' un errore che si previene,
        // non uno da tradurre bene.
        self.taglia();
        let corpo = self.corpo(&modello);
        let r = chiedi(
            self.trasporto,
            &base_url,
            &intestazioni,
            &corpo,
            &nome,
            in_casa,
        )
        .map_err(|e| {
            if let nova_cervelli::rete::Errore::LimiteUso { riprova_fra_s, .. } = &e {
                self.ultima.quota = Some(*riprova_fra_s);
            }
            motivo_di(e)
        })?;

        let chiamate: Vec<Chiamata> = r.tool_calls.iter().filter_map(chiamata_da).collect();
        // Il messaggio dell'assistente si mette **prima** di eseguire, con
        // dentro le sue chiamate: un `tool` che risponde a un `tool_calls`
        // che non c'e' e' una trascrizione invalida, e le API la rifiutano.
        let mut msg = json!({ "role": "assistant", "content": r.contenuto });
        if !r.tool_calls.is_empty() {
            msg["tool_calls"] = Value::Array(r.tool_calls.clone());
        }
        self.sessione.messaggi.push(msg);
        Ok(Risposta {
            contenuto: r.contenuto,
            chiamate,
        })
    }

    /// Un giro con una CLI agentica: si lancia, le si da' il prompt, si
    /// legge cosa ha stampato.
    ///
    /// **Non torna mai delle chiamate a strumenti**, e non e' una
    /// semplificazione: una CLI agentica ha gia' agito per conto suo mentre
    /// NOVA aspettava. Gli strumenti del turno non le si mandano nemmeno —
    /// non saprebbe cosa farsene, e il giro si chiude in un colpo solo.
    ///
    /// Quel che la memoria ha trovato non si passa qui: nel turno del demone
    /// e' gia' in coda alla domanda dell'utente (D160), e rimetterlo anche
    /// in testa vorrebbe dire dirlo due volte.
    async fn a_una_cli(&mut self, d: &nova_cervelli::cli::Dichiarata) -> Result<Risposta, String> {
        let eseguibile = crate::processo::trova(&d.binario);
        if let Some(perche) =
            nova_cervelli::cli::perche_non_pronto(&eseguibile, &d.binario, &d.nome)
        {
            return Err(perche);
        }
        self.taglia();
        let prompt = nova_cervelli::cli::prompt_completo(&self.righe(), "");
        // `ultimo:<forma>` diventa il nome piu' recente dell'elenco della CLI,
        // o niente, e allora sceglie lei (D377).
        let mut modello = crate::modelli::per_cli(d);
        let mut riprovato = false;
        // Una CLI che sa restare accesa, in una conversazione che la tiene,
        // non riparte da zero a ogni domanda (D462).
        let accesa = self.sessione.tieni_accesa && !d.accesa.is_empty();
        if !accesa {
            // Se ce n'era una accesa e adesso non la si vuole piu' (il campo
            // tolto dalla dichiarazione), non resta li' ad aspettare.
            self.sessione.accesa = None;
        }
        let testo = loop {
            let detto = if accesa {
                self.chiedi_alla_cli_accesa(d, &eseguibile, &modello)
                    .await?
            } else {
                Self::lancia_la_cli(d, &eseguibile, &modello, &prompt).await?
            };
            match detto {
                Ok(t) => break t,
                // La quota finita non e' un guasto (D414): si dice fra
                // quanto torna, e chi aspetta sa cosa fare.
                Err(e) if nova_guasti::cervelli::e_limite_uso(&e) => {
                    let secondi = quando_torna(&e).unwrap_or(QUOTA_CLAUDE_S);
                    self.ultima.quota = Some(secondi);
                    return Err(nova_cervelli::cli::quota_finita(&d.etichetta, secondi, &e));
                }
                Err(e) => {
                    // Il modello scelto dal catalogo puo' essere sparito
                    // dall'elenco della CLI dopo l'ultimo giro (D461): si
                    // rilegge l'elenco, e se e' cosi' si riprova una volta
                    // col modello di adesso.
                    if !riprovato {
                        if let Some(nuovo) = crate::modelli::dopo_un_rifiuto(d, &modello).await {
                            riprovato = true;
                            modello = nuovo;
                            continue;
                        }
                    }
                    return Err(e);
                }
            }
        };
        self.sessione
            .messaggi
            .push(json!({ "role": "assistant", "content": testo }));
        // La CLI accesa questa risposta l'ha data lei: l'ha vista.
        if accesa {
            let quanti = self.sessione.messaggi.len();
            if let Some(a) = self.sessione.accesa.as_mut() {
                a.visti = quanti;
            }
        }
        Ok(Risposta {
            contenuto: testo,
            chiamate: Vec::new(),
        })
    }

    /// Lancia la CLI per questa domanda sola, e aspetta che finisca. Fuori
    /// l'errore di chi non e' partito o ha sforato il tempo; dentro, cosa ha
    /// detto o perche' non ha detto niente.
    async fn lancia_la_cli(
        d: &nova_cervelli::cli::Dichiarata,
        eseguibile: &str,
        modello: &str,
        prompt: &str,
    ) -> Result<Result<String, String>, String> {
        let mut args = nova_cervelli::cli::argomenti(eseguibile, &d.args, modello);
        if !d.su_stdin {
            args.push(prompt.to_string());
        }
        let u = crate::processo::lancia(
            &args,
            if d.su_stdin { Some(prompt) } else { None },
            &d.cartella,
            d.secondi,
        )
        .await
        .map_err(|g| match g {
            crate::processo::Guaio::Troppo => {
                nova_cervelli::cli::non_ha_risposto(&d.etichetta, d.secondi)
            }
            crate::processo::Guaio::Muto(e) => format!("{} non e' partita: {e}", d.etichetta),
        })?;
        Ok(nova_cervelli::cli::cosa_ha_detto(
            &d.etichetta,
            &u.stdout,
            &u.stderr,
        ))
    }

    /// La stessa domanda a una CLI che resta accesa (D462): se c'e' gia', e
    /// va ancora bene, le si manda solo quello che non ha visto; se no se ne
    /// accende una, che riceve tutto.
    ///
    /// Per tutto il turno la CLI sta qui e non nella sessione: se il turno
    /// viene fermato, questa funzione smette di esistere e lei cade. Torna
    /// nella sessione solo dopo una risposta.
    async fn chiedi_alla_cli_accesa(
        &mut self,
        d: &nova_cervelli::cli::Dichiarata,
        eseguibile: &str,
        modello: &str,
    ) -> Result<Result<String, String>, String> {
        use crate::cli_accesa::{Accesa, Caduta};
        let riga = nova_cervelli::cli::argomenti(eseguibile, &d.accesa, modello);
        // Quella che c'e' va bene se e' partita con la stessa riga di comando
        // (lo stesso modello), e' viva, e non e' ferma da troppo; se no si
        // butta, e cade.
        let tenuta = self.sessione.accesa.take().and_then(|mut a| {
            (a.e_per(&riga, &d.cartella)
                && a.viva()
                && a.ferma_da() < crate::cli_accesa::spenta_dopo())
            .then_some(a)
        });
        let mut cli = match tenuta {
            Some(a) => a,
            None => Accesa::accendi(&riga, &d.cartella).map_err(|g| match g {
                crate::processo::Guaio::Troppo => {
                    nova_cervelli::cli::non_ha_risposto(&d.etichetta, d.secondi)
                }
                crate::processo::Guaio::Muto(e) => {
                    format!("{} non e' partita: {e}", d.etichetta)
                }
            })?,
        };
        let mut da_dire = nova_cervelli::accesa::da_mandare(&self.righe(), cli.visti);
        if da_dire.is_empty() {
            // Non dovrebbe succedere: un turno ha sempre una domanda nuova.
            // Se succede, meglio ridirle tutto che mandarle una riga vuota.
            da_dire = nova_cervelli::accesa::da_mandare(&self.righe(), 0);
        }
        match cli.chiedi(&da_dire, d.secondi).await {
            Ok(risposta) => {
                let detto = nova_cervelli::cli::cosa_ha_detto(&d.etichetta, &risposta, "");
                if detto.is_ok() {
                    self.sessione.accesa = Some(cli);
                }
                Ok(detto)
            }
            Err(Caduta::Troppo) => {
                Err(nova_cervelli::cli::non_ha_risposto(&d.etichetta, d.secondi))
            }
            Err(Caduta::Chiusa(e)) | Err(Caduta::Errore(e)) => {
                Ok(nova_cervelli::cli::cosa_ha_detto(&d.etichetta, "", &e))
            }
        }
    }

    /// Un giro con Claude Code: il filo lo tiene lui, NOVA gli passa la
    /// domanda.
    ///
    /// Diverso da una CLI qualunque in tre cose, e sono le tre ragioni per
    /// cui ha un gradino suo:
    ///
    /// - **la conversazione la tiene lui**, con `--resume`: gli si manda solo
    ///   l'ultima domanda — che nel turno del demone ha gia' in coda quel che
    ///   la memoria ha trovato — e il prompt di sistema solo quando la
    ///   sessione si apre;
    /// - **agisce coi suoi strumenti**, e quelli di NOVA gli arrivano dal
    ///   collegamento MCP che il demone ha scritto;
    /// - **chiede i permessi** allo sportello che il collegamento indica.
    ///
    /// Non torna mai chiamate a strumenti: quando risponde, ha gia' agito.
    async fn a_claude(&mut self, c: &Claude) -> Result<Risposta, String> {
        use nova_cervelli::claude;
        let eseguibile = nova_cervelli::cerca::dove_e_claude(&c.d.binario);
        if let Some(perche) = claude::perche_non_pronto(
            &eseguibile,
            std::path::Path::new(&eseguibile).exists(),
            nova_cervelli::cerca::credenziali().is_some(),
        ) {
            return Err(perche);
        }
        let righe = self.righe();
        let mut domanda = claude::ultimo_utente(&righe);
        if domanda.trim().is_empty() {
            self.sessione
                .messaggi
                .push(json!({ "role": "assistant", "content": "" }));
            return Ok(Risposta {
                contenuto: String::new(),
                chiamate: Vec::new(),
            });
        }
        let mut apertura = self.sessione.claude.is_empty();
        let sistema = claude::prompt_di_sistema(
            &righe,
            &utente(),
            &casa(),
            &c.vault,
            !c.mcp_config.is_empty(),
        );
        // Il prompt di sistema non viaggia sulla riga di comando: su Windows
        // la riga finisce a 8191 caratteri e il prompt da solo ne pesa piu'
        // di ottomila. Se il file non si scrive, si torna al prompt in linea.
        let mut file_prompt = if apertura {
            scrivi_prompt(&sistema, &c.file_prompt).unwrap_or_default()
        } else {
            String::new()
        };
        let mut imp = claude::Impostazioni {
            eseguibile,
            // `ultimo:<famiglia>` e i vecchi predefiniti diventano il nome piu'
            // recente del catalogo, o l'alias della famiglia (D377).
            model: crate::modelli::per_claude(&c.d.modello),
            autonomia: c.d.autonomia.clone(),
            max_turns: c.d.max_turns,
            session_id: self.sessione.claude.clone(),
            mcp_config: c.mcp_config.clone(),
            extra_args: c.d.extra_args.clone(),
            sportello: c.sportello.clone(),
        };
        let mut esito = lancia_claude(&imp, &sistema, &file_prompt, &domanda, c).await;
        // La conversazione da riprendere non c'e' piu' (D466): Claude Code
        // cancella le sue, di serie, dopo trenta giorni. Se ne apre una nuova, e quello che ci
        // si era detti glielo si ripassa, come a una CLI che non ricorda. Si
        // puo' riprovare perche' si e' fermato prima di fare qualcosa. Il 30
        // dicembre un Dot fermo da sette settimane ha fermato il suo progetto.
        if matches!(&esito, Err(e) if !apertura && nova_guasti::cervelli::conversazione_sparita(e))
        {
            tracing::info!("la conversazione di Claude Code non c'e' piu': ne apro una nuova");
            self.sessione.claude.clear();
            imp.session_id.clear();
            apertura = true;
            file_prompt = scrivi_prompt(&sistema, &c.file_prompt).unwrap_or_default();
            self.taglia();
            let mut scambi = self.righe();
            scambi.retain(|m| m.ruolo != "system");
            if scambi.len() > 1 {
                domanda = nova_cervelli::cli::prompt_completo(&scambi, "");
            }
            esito = lancia_claude(&imp, &sistema, &file_prompt, &domanda, c).await;
        }
        // Solo per il caso previsto: un Claude Code che non conosce
        // l'opzione col file. Qualunque altro errore risale intatto —
        // ripetere un turno che ha gia' agito sul computer sarebbe peggio
        // del guasto (D322).
        if let Err(e) = &esito {
            if apertura && !file_prompt.is_empty() && nova_guasti::cervelli::flag_file_ignoto(e) {
                imp.session_id.clear();
                esito = lancia_claude(&imp, &sistema, "", &domanda, c).await;
            }
        }
        let dati = esito?;
        if let Some(id) = dati.get("session_id").and_then(Value::as_str) {
            if !id.is_empty() {
                self.sessione.claude = id.to_string();
            }
        }
        let testo = dati
            .get("result")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if dati
            .get("is_error")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            if nova_guasti::cervelli::e_limite_uso(&testo) {
                let detto = testo.chars().take(300).collect::<String>();
                // Claude Code dice a che ora torna (D430): «You've hit your
                // session limit · resets 5:10pm». Se non lo dice, il quarto
                // d'ora di `LimiteUso` del Python, come prima.
                return Err(match quando_torna(&testo) {
                    Some(secondi) => {
                        self.ultima.quota = Some(secondi);
                        nova_cervelli::cli::quota_finita("Claude Code", secondi, &detto)
                    }
                    None => {
                        self.ultima.quota = Some(QUOTA_CLAUDE_S);
                        format!("Claude Code ha esaurito la quota: {detto}")
                    }
                });
            }
            return Err(nova_guasti::cervelli::perche_errore(&dati, c.d.max_turns));
        }
        self.ultima.costo_usd = dati
            .get("total_cost_usd")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let testo = nova_pitone::senza_bianchi(&testo).to_string();
        self.sessione
            .messaggi
            .push(json!({ "role": "assistant", "content": testo }));
        Ok(Risposta {
            contenuto: testo,
            chiamate: Vec::new(),
        })
    }
}

/// Quanto aspettare quando Claude Code dice di aver finito la quota senza
/// dire fino a quando: il `riprova_fra_s` di ripiego di `LimiteUso`.
pub const QUOTA_CLAUDE_S: i64 = 900;

/// Fra quanti secondi torna la quota, se chi l'ha finita lo dice: «Resets in
/// 2h4m26s» (Antigravity, D414) o «resets 5:10pm» (Claude Code, D430), con
/// l'ora del PC.
fn quando_torna(detto: &str) -> Option<i64> {
    nova_cervelli::cli::secondi_dichiarati(detto).or_else(|| {
        let ora = nova_platform::orologio::adesso();
        nova_cervelli::cli::secondi_fino_alle(detto, ora + nova_platform::fuso_secondi(ora))
    })
}

/// Chi e' l'utente, come lo chiama il Python (`getpass.getuser()`).
fn utente() -> String {
    std::env::var("USERNAME")
        .or_else(|_| std::env::var("USER"))
        .unwrap_or_else(|_| "l'utente".to_string())
}

/// La cartella dell'utente.
fn casa() -> String {
    std::env::var("USERPROFILE")
        .or_else(|_| std::env::var("HOME"))
        .unwrap_or_default()
}

/// La cartella di NOVA, quella accanto a `config.json`.
pub fn cartella_nova() -> std::path::PathBuf {
    nova_configurazione::dove::percorso()
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

/// Il prompt di sistema su disco, per passarne il percorso invece del testo.
///
/// Lo stesso file del Python: una sessione si apre da una parte o
/// dall'altra, mai da tutte e due insieme, e il file si riscrive ogni volta.
fn scrivi_prompt(testo: &str, nome: &str) -> Option<String> {
    let f = cartella_nova().join(if nome.is_empty() { "prompt_sistema.txt" } else { nome });
    std::fs::create_dir_all(f.parent()?).ok()?;
    std::fs::write(&f, testo).ok()?;
    Some(f.to_string_lossy().to_string())
}

/// Lancia Claude Code una volta, e ne legge la risposta.
///
/// Il testo della domanda va **su stdin**: su Windows `claude` e' un file
/// batch, e `cmd.exe` rianalizza la riga — un a capo in un argomento la
/// chiude li'.
async fn lancia_claude(
    imp: &nova_cervelli::claude::Impostazioni,
    sistema: &str,
    file_prompt: &str,
    domanda: &str,
    c: &Claude,
) -> Result<Value, String> {
    use nova_cervelli::claude;
    let args = claude::argomenti(imp, sistema, file_prompt);
    let u = crate::processo::lancia(&args, Some(domanda), &c.d.cartella, c.d.secondi)
        .await
        .map_err(|g| match g {
            crate::processo::Guaio::Troppo => {
                nova_cervelli::cli::non_ha_risposto("Claude Code", c.d.secondi)
            }
            crate::processo::Guaio::Muto(e) => format!("Claude Code non e' partito: {e}"),
        })?;
    if nova_pitone::senza_bianchi(&u.stdout).is_empty() {
        return Err(claude::senza_uscita(
            &u.stderr,
            args.join(" ").chars().count(),
        ));
    }
    let mut dati = claude::leggi_uscita(&u.stdout)?;
    // stderr viaggia dentro i dati: quando `result` e' vuoto — e capita — e'
    // spesso l'unica riga che spiega qualcosa, e `perche_errore` la usa.
    dati["_stderr"] = Value::String(u.stderr);
    dati["_codice"] = json!(u.codice);
    Ok(dati)
}

/// Perche' il cervello non ha risposto, in una frase.
///
/// `Errore` distingue tre cose che vanno raccontate diverse - la quota
/// finita non e' un guasto, e' un «non adesso» - ma il giro qui sopra ha
/// bisogno di **una** frase, e sceglierla e' un lavoro suo.
pub fn motivo_di(e: nova_cervelli::rete::Errore) -> String {
    use nova_cervelli::rete::Errore::*;
    match e {
        LimiteUso {
            messaggio,
            riprova_fra_s,
        } => {
            let minuti = std::cmp::max(1, (riprova_fra_s + 59) / 60);
            format!("{messaggio} Riprovo fra circa {minuti} minuti.")
        }
        Fornitore(m) => m,
        Irraggiungibile(m) => m,
    }
}

/// Da un `tool_call` come lo manda il fornitore a una chiamata del turno.
///
/// Gli argomenti restano **testo**: renderli sarebbe serializzazione, e due
/// serializzatori scrivono lo stesso oggetto in modo diverso. Chi li esegue
/// li legge; chi conta le ripetizioni li confronta cosi' come sono arrivati.
pub fn chiamata_da(v: &Value) -> Option<Chiamata> {
    let f = v.get("function")?;
    let nome = f.get("name")?.as_str()?.to_string();
    let argomenti = match f.get("arguments") {
        Some(Value::String(s)) => s.clone(),
        Some(altro) => altro.to_string(),
        None => "{}".to_string(),
    };
    Some(Chiamata { nome, argomenti })
}

#[async_trait]
impl Mondo for MondoVero<'_> {
    async fn chiedi(&mut self) -> Result<Risposta, String> {
        // Il gradino si copia: i due giri qui sotto prendono `self` per
        // intero, e tenerne in mano un pezzo in prestito li' fermerebbe.
        // Una `Dichiarata` e' fatta di stringhe corte e si copia una volta
        // per turno.
        let Some(g) = self.ora().cloned() else {
            // Una scala vuota non e' una scala corta: senza questa riga si
            // usciva dicendo «e' un processo» di un gradino che non c'e'.
            return Err("non c'e' nessun cervello configurato a cui chiedere. \
                        Apri il pannello dei cervelli e scegline almeno uno."
                .to_string());
        };
        match g {
            Gradino::Indirizzo { .. } => self.a_un_indirizzo().await,
            Gradino::Cli { ref come, .. } => self.a_una_cli(come).await,
            Gradino::Claude { ref come, .. } => self.a_claude(come).await,
        }
    }

    async fn esegui(&mut self, c: &Chiamata) -> (Andata, String) {
        let argomenti: Value = serde_json::from_str(&c.argomenti).unwrap_or(json!({}));
        // Prima il permesso. Un no non e' un fallimento del modello — e'
        // la scelta di chi comanda — e contarlo come tale lo farebbe salire
        // di gradino, cioe' mandare il compito fuori dal PC perche' l'utente
        // ha detto di no (`Andata::Negata`).
        if let Err(testo) = self.esecutore.permesso(&c.nome, &argomenti).await {
            self.sessione.messaggi.push(json!({
                "role": "tool",
                "name": c.nome,
                "content": testo,
            }));
            return (Andata::Negata, String::new());
        }
        let (testo, andata, errore) = match self.esecutore.esegui(&c.nome, argomenti).await {
            Ok(v) => {
                let t = match &v {
                    Value::String(s) => s.clone(),
                    altro => altro.to_string(),
                };
                (t, Andata::Riuscita, String::new())
            }
            Err(e) => (format!("ERRORE: {e}"), Andata::Fallita, e),
        };
        self.sessione.messaggi.push(json!({
            "role": "tool",
            "name": c.nome,
            "content": testo,
        }));
        (andata, errore)
    }

    async fn sali(&mut self, errori: &[String]) {
        if self.gradino + 1 >= self.sessione.gradini.len() {
            // Non c'e' niente sopra, e dirlo e' meglio che fingere di aver
            // fatto qualcosa: il turno prosegue da dov'e'.
            self.sessione.messaggi.push(json!({
                "role": "user",
                "content": format!(
                    "[nota di sistema] Non c'e' un gradino piu' alto di «{}» a cui \
                     delegare: prosegui come puoi, oppure spiega all'utente cosa ti \
                     blocca.",
                    self.ora().map_or("", Gradino::nome)
                ),
            }));
            return;
        }
        self.gradino += 1;
        self.sessione.deleghe += 1;
        let motivo = if errori.is_empty() {
            "troppe chiamate senza arrivare a una risposta".to_string()
        } else {
            format!("{} tentativi falliti di fila", errori.len())
        };
        let ultimi: Vec<String> = errori.iter().rev().take(3).rev().cloned().collect();
        let contesto = if ultimi.is_empty() {
            "Ha raccolto contesto a lungo senza produrre una risposta.".to_string()
        } else {
            format!("Ecco cosa e' andato storto:\n- {}", ultimi.join("\n- "))
        };
        self.sessione.messaggi.push(json!({
            "role": "user",
            "content": format!(
                "[nota di sistema] Passo a «{}» dopo {motivo}.\n\
                 Un assistente meno capace ci ha provato senza riuscirci.\n{contesto}",
                self.ora().map_or("", Gradino::nome)
            ),
        }));
    }

    fn annota(&mut self, nota: &str) {
        // In coda al risultato, non al posto suo: e' un'osservazione, non un
        // esito. Se non c'e' niente in coda a cui attaccarla, diventa un
        // messaggio suo invece di sparire.
        if let Some(ultimo) = self.sessione.messaggi.last_mut() {
            if let Some(Value::String(c)) = ultimo.get_mut("content") {
                c.push_str(nota);
                return;
            }
        }
        self.sessione
            .messaggi
            .push(json!({ "role": "user", "content": nota }));
    }

    fn consegna(&mut self, testo: &str) {
        self.consegnato.push(testo.to_string());
    }
}

#[cfg(test)]
mod prove {
    use super::Come;
    use super::*;
    use nova_cervelli::rete::{Esito, Muto};
    use std::sync::Mutex;

    /// Un trasporto che risponde da un copione, e si ricorda cosa gli e'
    /// stato mandato: la forma della trascrizione si guarda da li'.
    struct Copione {
        risposte: Mutex<Vec<String>>,
        mandati: Mutex<Vec<Value>>,
    }

    impl Copione {
        fn con(risposte: &[String]) -> Self {
            Copione {
                risposte: Mutex::new(risposte.to_vec()),
                mandati: Mutex::new(Vec::new()),
            }
        }
    }

    impl Trasporto for Copione {
        fn posta(&self, _url: &str, _int: &[(String, String)], corpo: &str) -> Result<Esito, Muto> {
            self.mandati
                .lock()
                .unwrap()
                .push(serde_json::from_str(corpo).unwrap_or(Value::Null));
            let mut r = self.risposte.lock().unwrap();
            if r.is_empty() {
                return Err(Muto::Connessione);
            }
            Ok(Esito {
                codice: 200,
                corpo: r.remove(0),
                riprova_fra: None,
            })
        }
    }

    struct Finge(&'static str);

    #[async_trait]
    impl Esecutore for Finge {
        async fn esegui(&self, _nome: &str, _a: Value) -> Result<Value, String> {
            if self.0.starts_with("ERRORE") {
                Err(self.0.trim_start_matches("ERRORE: ").to_string())
            } else {
                Ok(json!(self.0))
            }
        }
    }

    /// Un esecutore davanti a cui la persona dice sempre di no.
    struct DiceNo;

    #[async_trait]
    impl Esecutore for DiceNo {
        async fn permesso(&self, _nome: &str, _a: &Value) -> Result<(), String> {
            Err("AZIONE RIFIUTATA".into())
        }
        async fn esegui(&self, _nome: &str, _a: Value) -> Result<Value, String> {
            panic!("una chiamata negata non si esegue");
        }
    }

    #[tokio::test]
    async fn un_no_non_si_esegue_e_non_e_un_fallimento() {
        // Un no contato come fallimento farebbe salire di gradino: il compito
        // uscirebbe dal PC perche' l'utente ha detto di no.
        let t = Copione::con(&[]);
        let mut sess = sessione(2);
        let mut m = mondo(&t, &DiceNo, &mut sess);
        let (andata, errore) = m
            .esegui(&Chiamata {
                nome: "shell_exec".into(),
                argomenti: "{}".into(),
            })
            .await;
        assert_eq!(andata, Andata::Negata);
        assert!(errore.is_empty());
        let ultimo = m.sessione.messaggi.last().unwrap();
        assert_eq!(ultimo["role"], "tool");
        assert_eq!(ultimo["content"], "AZIONE RIFIUTATA");
    }

    fn dice(contenuto: &str, chiamate: &[(&str, &str)]) -> String {
        let tc: Vec<Value> = chiamate
            .iter()
            .enumerate()
            .map(|(i, (n, a))| {
                json!({
                    "id": format!("c{i}"),
                    "type": "function",
                    "function": { "name": n, "arguments": a }
                })
            })
            .collect();
        let mut m = json!({ "role": "assistant", "content": contenuto });
        if !tc.is_empty() {
            m["tool_calls"] = Value::Array(tc);
        }
        json!({ "choices": [{ "message": m }] }).to_string()
    }

    /// Una sessione da banco: la scala che serve, e una domanda gia' dentro.
    ///
    /// Sta separata dal mondo perche' **deve** sopravvivergli: e' il punto di
    /// tutta questa forma, e se qui si potesse scrivere in una riga sola
    /// vorrebbe dire che non e' stato separato niente.
    fn sessione(quanti: usize) -> Sessione {
        let mut s = Sessione::nuova(
            "sistema",
            (0..quanti)
                .map(|i| {
                    Gradino::nuovo(
                        &format!("g{i}"),
                        nova_scala::Specie::Api,
                        "http://x",
                        &format!("m{i}"),
                        vec![],
                        true,
                        Come::Niente,
                    )
                })
                .collect(),
        );
        s.messaggi = vec![json!({"role": "user", "content": "ciao"})];
        s
    }

    fn mondo<'a>(t: &'a Copione, e: &'a dyn Esecutore, s: &'a mut Sessione) -> MondoVero<'a> {
        MondoVero {
            trasporto: t,
            esecutore: e,
            sessione: s,
            gradino: 0,
            strumenti: vec![],
            consegnato: vec![],
            ultima: Ultima::default(),
        }
    }

    #[tokio::test]
    async fn la_risposta_entra_in_conversazione_prima_che_si_esegua() {
        // La regola che tiene in piedi la trascrizione: il `tool` risponde a
        // un `tool_calls` che deve gia' esserci.
        let t = Copione::con(&[dice("guardo", &[("leggi", "{\"p\":\"a\"}")])]);
        let e = Finge("il contenuto");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        let r = m.chiedi().await.unwrap();
        assert_eq!(r.chiamate.len(), 1);
        assert_eq!(r.chiamate[0].nome, "leggi");
        assert_eq!(m.sessione.messaggi.len(), 2);
        assert!(m.sessione.messaggi[1]["tool_calls"].is_array());
        m.esegui(&r.chiamate[0]).await;
        assert_eq!(m.sessione.messaggi[2]["role"], "tool");
        assert_eq!(m.sessione.messaggi[2]["content"], "il contenuto");
    }

    #[tokio::test]
    async fn senza_strumenti_il_campo_non_si_manda_affatto() {
        // Una lista vuota non e' «nessuno strumento»: e' un campo in piu' che
        // qualche fornitore rifiuta.
        let t = Copione::con(&[dice("ecco", &[])]);
        let e = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        m.chiedi().await.unwrap();
        let mandato = &t.mandati.lock().unwrap()[0];
        assert!(mandato.get("tools").is_none(), "{mandato}");
        assert_eq!(mandato["model"], "m0");
    }

    #[tokio::test]
    async fn uno_strumento_che_fallisce_si_vede_nel_testo_e_nel_verdetto() {
        let t = Copione::con(&[dice("", &[("leggi", "{}")])]);
        let e = Finge("ERRORE: non trovo il file");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        let r = m.chiedi().await.unwrap();
        let (andata, motivo) = m.esegui(&r.chiamate[0]).await;
        assert_eq!(andata, Andata::Fallita);
        assert_eq!(motivo, "non trovo il file");
        assert!(m.sessione.messaggi.last().unwrap()["content"]
            .as_str()
            .unwrap()
            .starts_with("ERRORE"));
    }

    #[tokio::test]
    async fn gli_argomenti_restano_come_sono_arrivati() {
        // Il testo passa **identico**, spazi compresi. Non e' pignoleria:
        // il gemello Python confronta le impronte sulla stringa che il
        // fornitore ha mandato, e un serializzatore che «sistema» la
        // spaziatura farebbe divergere i due lati su una cosa che nessuno
        // dei due sta decidendo.
        let arrivato = "{\"b\": 1, \"a\": 2}";
        let t = Copione::con(&[dice("", &[("x", arrivato)])]);
        let e = Finge("ok");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        let r = m.chiedi().await.unwrap();
        assert_eq!(r.chiamate[0].argomenti, arrivato);
    }

    #[tokio::test]
    async fn la_nota_si_attacca_in_coda_al_risultato() {
        let t = Copione::con(&[dice("", &[("x", "{}")])]);
        let e = Finge("il risultato");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        let r = m.chiedi().await.unwrap();
        m.esegui(&r.chiamate[0]).await;
        m.annota("\n\n[nota di sistema] stai girando");
        let ultimo = m.sessione.messaggi.last().unwrap();
        assert_eq!(ultimo["role"], "tool");
        assert!(ultimo["content"]
            .as_str()
            .unwrap()
            .starts_with("il risultato"));
        assert!(ultimo["content"].as_str().unwrap().contains("stai girando"));
    }

    #[tokio::test]
    async fn salire_cambia_gradino_e_lo_dice_con_gli_errori() {
        let t = Copione::con(&[]);
        let e = Finge("x");
        let mut sess = sessione(2);
        let mut m = mondo(&t, &e, &mut sess);
        m.sali(&["uno".into(), "due".into()]).await;
        assert_eq!(m.gradino, 1);
        assert_eq!(m.sessione.deleghe, 1);
        let nota = m.sessione.messaggi.last().unwrap()["content"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(nota.contains("«g1»"), "{nota}");
        assert!(nota.contains("2 tentativi falliti"), "{nota}");
        assert!(nota.contains("- uno") && nota.contains("- due"), "{nota}");
    }

    #[tokio::test]
    async fn sopra_lultimo_gradino_non_si_finge_di_aver_fatto_qualcosa() {
        let t = Copione::con(&[]);
        let e = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        m.sali(&[]).await;
        assert_eq!(m.gradino, 0, "non c'era dove salire");
        assert_eq!(m.sessione.deleghe, 0);
        let nota = m.sessione.messaggi.last().unwrap()["content"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(nota.contains("Non c'e' un gradino piu' alto"), "{nota}");
    }

    #[tokio::test]
    async fn degli_errori_si_portano_gli_ultimi_tre_in_ordine() {
        let t = Copione::con(&[]);
        let e = Finge("x");
        let mut sess = sessione(2);
        let mut m = mondo(&t, &e, &mut sess);
        m.sali(&["a".into(), "b".into(), "c".into(), "d".into()])
            .await;
        let nota = m.sessione.messaggi.last().unwrap()["content"]
            .as_str()
            .unwrap()
            .to_string();
        assert!(!nota.contains("- a"), "il piu' vecchio si lascia: {nota}");
        assert!(
            nota.contains("- b\n- c\n- d"),
            "e gli altri in ordine: {nota}"
        );
        assert!(
            nota.contains("4 tentativi"),
            "ma il conto e' di tutti: {nota}"
        );
    }

    #[tokio::test]
    async fn claude_code_che_non_ce_lo_dice_prima_di_lanciarlo() {
        // Le tre domande del pannello, nello stesso ordine: c'e'? esiste? ha
        // fatto l'accesso? Qui la seconda: un binario indicato che non esiste
        // si dice per quello che e', invece di provare a lanciarlo.
        let t = Copione::con(&[dice("non dovrei arrivare qui", &[])]);
        let e = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        let c = Claude {
            d: nova_cervelli::claude::dichiarato(
                &json!({"brains": {"claude_binary": "/non/esiste/claude"}}),
            ),
            ..Default::default()
        };
        m.sessione.gradini = vec![Gradino::nuovo(
            "claude",
            nova_scala::Specie::Claude,
            "http://x",
            "m",
            vec![],
            false,
            Come::Claude(&c),
        )];
        let motivo = m.chiedi().await.unwrap_err();
        assert!(
            motivo.contains("eseguibile inesistente: /non/esiste/claude"),
            "{motivo}"
        );
        assert!(
            t.mandati.lock().unwrap().is_empty(),
            "non doveva mandare niente a nessuno"
        );
    }

    #[test]
    fn il_modello_di_claude_viene_dal_gradino_poi_dalla_configurazione() {
        let c = config(
            &["a", "b"],
            &[("a", "claude", "", false), ("b", "claude", "haiku", false)],
        );
        let s = scala_vera(&c, &recapiti());
        let modelli: Vec<&str> = s
            .iter()
            .map(|g| match g {
                Gradino::Claude { come, .. } => come.d.modello.as_str(),
                _ => "",
            })
            .collect();
        assert_eq!(modelli, ["opus-di-scorta", "haiku"]);
    }

    #[tokio::test]
    async fn per_una_cli_lindirizzo_si_butta_e_si_tiene_come_si_lancia() {
        // L'indirizzo, tenuto, lascerebbe credere che serva a qualcosa; la
        // dichiarazione invece serve eccome, ed e' l'unica cosa che dice
        // **che programma** e' quel gradino.
        let d = nova_cervelli::cli::dichiarata("gemini", &json!({"binary": "gemini-cli"}));
        let g = Gradino::nuovo(
            "gemini",
            nova_scala::Specie::Cli,
            "http://inventato",
            "m",
            vec![],
            false,
            Come::Cli(&d),
        );
        let Gradino::Cli { nome, come } = &g else {
            panic!("{g:?}");
        };
        assert_eq!(
            (nome.as_str(), come.binario.as_str()),
            ("gemini", "gemini-cli")
        );
        assert_eq!(g.nome(), "gemini");
        assert!(g.indirizzo().is_none(), "un processo non ha un indirizzo");
        // Senza dichiarazione non sparisce: si chiama come il suo binario.
        let orfana = Gradino::nuovo(
            "glm",
            nova_scala::Specie::Cli,
            "",
            "",
            vec![],
            false,
            Come::Niente,
        );
        assert!(matches!(&orfana, Gradino::Cli { come, .. } if come.binario == "glm"));
        let l = Gradino::nuovo(
            "locale",
            nova_scala::Specie::Locale,
            "http://casa",
            "m",
            vec![],
            true,
            Come::Niente,
        );
        assert!(matches!(l, Gradino::Indirizzo { .. }), "{l:?}");
    }

    #[tokio::test]
    async fn una_cli_si_lancia_davvero_e_quel_che_stampa_e_la_risposta() {
        if !cfg!(unix) {
            return;
        }
        let t = Copione::con(&[]);
        let e = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        let d = nova_cervelli::cli::dichiarata(
            "finta",
            &json!({"binary": "/bin/sh", "args": ["-c", "cat >/dev/null; echo 'ho fatto io'"]}),
        );
        m.sessione.gradini = vec![Gradino::Cli {
            nome: "finta".into(),
            come: Box::new(d),
        }];
        m.sessione.messaggi = vec![json!({"role": "user", "content": "ciao"})];
        let r = m.chiedi().await.unwrap();
        assert_eq!(r.contenuto, "ho fatto io");
        assert!(
            r.chiamate.is_empty(),
            "una CLI agentica ha gia' agito: non chiede strumenti a NOVA"
        );
        assert_eq!(
            m.sessione.messaggi.last().unwrap()["content"],
            "ho fatto io",
            "la risposta entra in conversazione come quella di un cervello qualunque"
        );
        assert!(
            t.mandati.lock().unwrap().is_empty(),
            "una CLI non e' un indirizzo: non doveva partire nessuna richiesta"
        );
    }

    #[tokio::test]
    async fn una_cli_che_non_ce_lo_dice_prima_di_lanciarla() {
        let t = Copione::con(&[]);
        let e = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        m.sessione.gradini = vec![Gradino::Cli {
            nome: "assente".into(),
            come: Box::new(nova_cervelli::cli::dichiarata(
                "assente",
                &json!({"binary": "non-esiste-questo-programma-qui"}),
            )),
        }];
        let motivo = m.chiedi().await.unwrap_err();
        // «Installalo» da solo manderebbe a reinstallare una cosa che c'e'
        // gia': un processo eredita il PATH da quando e' partito (D193).
        assert!(motivo.contains("riavvia NOVA"), "{motivo}");
        assert!(
            motivo.contains("non-esiste-questo-programma-qui"),
            "{motivo}"
        );
    }

    #[tokio::test]
    async fn una_cli_che_non_stampa_niente_e_un_guasto_non_una_risposta_vuota() {
        if !cfg!(unix) {
            return;
        }
        let t = Copione::con(&[]);
        let e = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        m.sessione.gradini = vec![Gradino::Cli {
            nome: "muta".into(),
            come: Box::new(nova_cervelli::cli::dichiarata(
                "muta",
                &json!({"binary": "/bin/sh",
                        "args": ["-c", "cat >/dev/null; echo 'manca la chiave' >&2"]}),
            )),
        }];
        m.sessione.messaggi = vec![json!({"role": "user", "content": "ciao"})];
        let motivo = m.chiedi().await.unwrap_err();
        assert!(motivo.contains("Muta"), "l'etichetta dedotta: {motivo}");
        assert!(
            motivo.contains("manca la chiave"),
            "cio' che spiega il guasto sta su stderr, e buttarlo via \
             lascerebbe un errore che non dice niente: {motivo}"
        );
        assert_eq!(
            m.sessione.messaggi.len(),
            1,
            "un guasto non entra in conversazione come se fosse una risposta"
        );
    }

    /// D462: la CLI accesa conta i messaggi che ha visto. Se il taglio ne
    /// toglie dalla testa, il suo conto scende con loro: se no alla domanda
    /// dopo crederebbe di aver gia' visto messaggi che non ha visto.
    #[tokio::test]
    async fn tagliare_sposta_il_conto_della_cli_accesa() {
        if !cfg!(unix) {
            return;
        }
        let c = Copione::con(&[]);
        let f = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&c, &f, &mut sess);
        m.sessione.misure = Misure {
            tetto: 8,
            fondo: 6,
            disponibili: 0,
        };
        m.sessione.messaggi = vec![json!({"role": "system", "content": "s"})];
        for i in 0..8 {
            m.sessione
                .messaggi
                .push(json!({"role": "user", "content": format!("domanda {i}")}));
            m.sessione
                .messaggi
                .push(json!({"role": "assistant", "content": format!("risposta {i}")}));
        }
        let prima = m.sessione.messaggi.len();
        let mut accesa =
            crate::cli_accesa::Accesa::accendi(&["/bin/sh".into(), "-c".into(), "cat".into()], "")
                .unwrap();
        accesa.visti = prima;
        m.sessione.accesa = Some(accesa);
        m.taglia();
        let dopo = m.sessione.messaggi.len();
        assert!(dopo < prima, "doveva tagliare: {dopo} messaggi");
        assert_eq!(m.sessione.accesa.as_ref().unwrap().visti, dopo);
        // Una che aveva visto poco non scende sotto il primo messaggio.
        m.sessione.accesa.as_mut().unwrap().visti = 2;
        for i in 0..8 {
            m.sessione
                .messaggi
                .push(json!({"role": "user", "content": format!("altra {i}")}));
        }
        m.taglia();
        assert_eq!(m.sessione.accesa.as_ref().unwrap().visti, 1);
    }

    #[tokio::test]
    async fn tagliare_non_perde_i_campi_che_non_guarda() {
        // Del messaggio si guardano ruolo e testo, ma di un messaggio che
        // **resta** si tiene tutto: un `tool_call_id` perso e' una
        // trascrizione che l'API rifiuta, e l'utente legge un errore di
        // formato per una conversazione che era solo lunga.
        let c = Copione::con(&[]);
        let f = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&c, &f, &mut sess);
        m.sessione.misure = Misure {
            tetto: 8,
            fondo: 6,
            disponibili: 0,
        };
        m.sessione.messaggi = vec![json!({"role": "system", "content": "s"})];
        for i in 0..8 {
            m.sessione.messaggi.push(json!({
                "role": "assistant",
                "content": format!("passo {i}"),
                "tool_calls": [{"id": format!("c{i}"), "type": "function"}],
            }));
            m.sessione.messaggi.push(json!({
                "role": "tool", "tool_call_id": format!("c{i}"), "content": "fatto",
            }));
        }
        m.taglia();
        assert!(
            m.sessione.messaggi.len() < 17,
            "doveva tagliare: {} messaggi",
            m.sessione.messaggi.len()
        );
        // Non basta che non manchi niente a cio' che e' rimasto: deve essere
        // rimasto qualcosa da controllare, o questa prova non guarda niente.
        assert!(
            m.sessione.messaggi.iter().any(|x| x["role"] == "assistant"),
            "nessun assistente sopravvissuto"
        );
        assert!(
            m.sessione.messaggi.iter().any(|x| x["role"] == "tool"),
            "nessuna risposta di strumento sopravvissuta"
        );
        for msg in &m.sessione.messaggi {
            if msg["role"] == "assistant" {
                assert!(msg.get("tool_calls").is_some(), "chiamate perse: {msg}");
            }
            if msg["role"] == "tool" {
                assert!(
                    msg.get("tool_call_id").is_some(),
                    "identificativo perso: {msg}"
                );
            }
        }
    }

    fn config(scala: &[&str], tiers: &[(&str, &str, &str, bool)]) -> nova_scala::Configurazione {
        nova_scala::Configurazione {
            tiers: tiers
                .iter()
                .map(|(nome, brain, model, locale)| nova_scala::Gradino {
                    nome: (*nome).to_string(),
                    brain: (*brain).to_string(),
                    model: (*model).to_string(),
                    locale: *locale,
                    ..Default::default()
                })
                .collect(),
            scala_dichiarata: scala.iter().map(|s| (*s).to_string()).collect(),
            ..Default::default()
        }
    }

    fn recapiti() -> Recapiti {
        Recapiti {
            locale_url: "http://127.0.0.1:8080".into(),
            locale_modello: "gemma".into(),
            api_url: "https://api.esempio.com".into(),
            api_modello: "gpt-di-serie".into(),
            api_chiave: "sk-segretissima".into(),
            claude: nova_cervelli::claude::dichiarato(
                &json!({"brains": {"claude_model": "opus-di-scorta"}}),
            ),
            cli: vec![nova_cervelli::cli::dichiarata(
                "gemini",
                &json!({"binary": "gemini-cli", "model": "gemini-2.5-pro"}),
            )],
        }
    }

    #[test]
    fn la_scala_si_costruisce_nellordine_dichiarato_non_in_quello_delle_chiavi() {
        // Basta che un programma riordini le chiavi del file - e il pannello
        // lo faceva - perche' «standard» finisca dopo «difficile» e non ci
        // sia piu' niente sopra a cui salire.
        let c = config(
            &["locale", "standard", "difficile"],
            &[
                ("difficile", "claude", "opus", false),
                ("locale", "locale", "", true),
                ("standard", "claude", "sonnet", false),
            ],
        );
        let s = scala_vera(&c, &recapiti());
        let nomi: Vec<&str> = s.iter().map(Gradino::nome).collect();
        assert_eq!(nomi, ["locale", "standard", "difficile"]);
    }

    #[test]
    fn un_gradino_non_elencato_si_accoda_invece_di_sparire() {
        let c = config(
            &["locale"],
            &[
                ("locale", "locale", "", true),
                ("aggiunto_a_mano", "api", "x", false),
            ],
        );
        let s = scala_vera(&c, &recapiti());
        let nomi: Vec<&str> = s.iter().map(Gradino::nome).collect();
        assert_eq!(nomi, ["locale", "aggiunto_a_mano"]);
    }

    #[test]
    fn ogni_specie_diventa_il_gradino_giusto() {
        let c = config(
            &["l", "a", "c", "g"],
            &[
                ("l", "locale", "", true),
                ("a", "api", "", false),
                ("c", "claude", "opus", false),
                ("g", "gemini", "", false),
            ],
        );
        let s = scala_vera(&c, &recapiti());
        assert!(matches!(&s[0], Gradino::Indirizzo { base_url, modello, .. }
                         if base_url == "http://127.0.0.1:8080" && modello == "gemma"));
        assert!(matches!(&s[1], Gradino::Indirizzo { base_url, modello, .. }
                         if base_url == "https://api.esempio.com" && modello == "gpt-di-serie"));
        assert!(
            matches!(s[2], Gradino::Claude { .. }),
            "claude e' un processo, non un indirizzo"
        );
        assert!(
            matches!(&s[3], Gradino::Cli { come, .. } if come.binario == "gemini-cli"
                     && come.modello == "gemini-2.5-pro"),
            "una CLI dichiarata e' un processo, e si porta dietro come si lancia: {:?}",
            s[3]
        );
    }

    #[test]
    fn il_modello_scritto_sul_gradino_vince_su_quello_di_scorta() {
        let c = config(&["a"], &[("a", "api", "quello-che-voglio-io", false)]);
        let s = scala_vera(&c, &recapiti());
        assert!(matches!(&s[0], Gradino::Indirizzo { modello, .. }
                         if modello == "quello-che-voglio-io"));
    }

    #[test]
    fn la_chiave_va_solo_dove_serve_e_solo_nelle_intestazioni() {
        let c = config(
            &["l", "a"],
            &[("l", "locale", "", true), ("a", "api", "", false)],
        );
        let s = scala_vera(&c, &recapiti());
        let Gradino::Indirizzo {
            intestazioni: casa, ..
        } = &s[0]
        else {
            panic!()
        };
        let Gradino::Indirizzo {
            intestazioni: fuori,
            ..
        } = &s[1]
        else {
            panic!()
        };
        assert!(
            casa.iter().all(|(k, _)| k != "Authorization"),
            "un server in casa non chiede chiavi, e mandarne una vuota e' peggio"
        );
        assert!(fuori
            .iter()
            .any(|(k, v)| k == "Authorization" && v == "Bearer sk-segretissima"));
        // E da nessun'altra parte: il nome del gradino e l'indirizzo li legge
        // il modello nei messaggi d'errore.
        for g in &s {
            assert!(!g.nome().contains("sk-"), "la chiave non entra nel nome");
        }
    }

    #[test]
    fn con_solo_locale_niente_esce_dal_pc() {
        let mut c = config(
            &["locale", "standard", "difficile"],
            &[
                ("locale", "locale", "", true),
                ("standard", "claude", "sonnet", false),
                ("difficile", "api", "", false),
            ],
        );
        c.solo_locale = true;
        let s = scala_vera(&c, &recapiti());
        let nomi: Vec<&str> = s.iter().map(Gradino::nome).collect();
        assert_eq!(nomi, ["locale"], "con solo_locale la scala finisce in casa");
    }

    #[test]
    fn una_scala_vuota_non_esiste() {
        // Non e' una scala corta: e' un turno che non puo' cominciare.
        let mut c = config(&["standard"], &[("standard", "claude", "sonnet", false)]);
        c.solo_locale = true;
        let s = scala_vera(&c, &recapiti());
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].nome(), "locale");
        assert_eq!(
            scala_vera(&nova_scala::Configurazione::default(), &recapiti()).len(),
            1
        );
    }

    #[tokio::test]
    async fn senza_nessun_cervello_lo_dice_invece_di_esplodere() {
        // `ora()` faceva `len() - 1` su un vettore che puo' essere vuoto: un
        // panico al primo turno di chi ha configurato male i cervelli. Un
        // panico non e' un messaggio d'errore, e' NOVA che sparisce.
        let c = Copione::con(&[]);
        let f = Finge("x");
        let mut sess = sessione(0);
        let mut m = mondo(&c, &f, &mut sess);
        let motivo = m.chiedi().await.expect_err("non doveva riuscire");
        assert!(motivo.contains("nessun cervello"), "{motivo}");
        assert!(
            c.mandati.lock().unwrap().is_empty(),
            "non doveva mandare niente a nessuno"
        );
    }

    #[tokio::test]
    async fn due_turni_di_fila_si_ricordano_del_primo() {
        // Il punto di avere una sessione: il secondo turno vede quel che si
        // e' detto nel primo. Con la conversazione dentro il mondo questo
        // non si poteva nemmeno scrivere - il mondo moriva con il turno, e
        // con lui la memoria.
        let c = Copione::con(&[
            r#"{"choices":[{"message":{"content":"ciao Gio"}}]}"#.to_string(),
            r#"{"choices":[{"message":{"content":"te l'ho gia' detto"}}]}"#.to_string(),
        ]);
        let f = Finge("x");
        let mut sess = sessione(1);
        sess.messaggi = vec![json!({"role": "system", "content": "sistema"})];

        sess.chiede("come mi chiamo");
        {
            let mut m = mondo(&c, &f, &mut sess);
            m.chiedi().await.expect("primo turno");
        }
        sess.chiede("e adesso?");
        {
            let mut m = mondo(&c, &f, &mut sess);
            m.chiedi().await.expect("secondo turno");
        }

        assert_eq!(
            sess.quanti(),
            5,
            "sistema, domanda, risposta, domanda, risposta"
        );
        let mandati = c.mandati.lock().unwrap();
        let secondo = mandati[1]["messages"].as_array().unwrap();
        assert_eq!(
            secondo.len(),
            4,
            "il secondo turno non ha portato con se' il primo"
        );
        assert_eq!(secondo[1]["content"], "come mi chiamo");
        assert_eq!(secondo[2]["content"], "ciao Gio");
    }

    #[tokio::test]
    async fn il_gradino_riparte_da_capo_ma_le_deleghe_no() {
        // Essere saliti sul terzo gradino e' di **questo** turno: se non si
        // tornasse giu', una domanda difficile manderebbe fuori casa anche
        // tutte quelle facili che vengono dopo. Il conto delle deleghe
        // invece non torna indietro, o due deleghe diverse finiscono con lo
        // stesso identificativo (D218).
        let c = Copione::con(&[]);
        let f = Finge("x");
        let mut sess = sessione(3);
        {
            let mut m = mondo(&c, &f, &mut sess);
            m.sali(&["rotto".to_string()]).await;
            m.sali(&["rotto".to_string()]).await;
            assert_eq!(m.gradino, 2);
        }
        assert_eq!(sess.deleghe, 2);
        {
            let m = mondo(&c, &f, &mut sess);
            assert_eq!(m.gradino, 0, "il turno nuovo riparte dal cervello di casa");
            assert_eq!(m.sessione.deleghe, 2, "ma il conto delle deleghe no");
        }
    }

    #[tokio::test]
    async fn i_campi_tornano_sulla_riga_giusta_comunque_si_tagli() {
        // Rimettere `tool_calls` e `tool_call_id` al loro posto si regge su
        // una sola cosa: che `nova_contesto::taglia` tolga solo dalla testa
        // della coda, mai dal mezzo. Questa prova la mette alla frusta su
        // tante forme diverse - tetti, fondi, spazi, risposte di strumento in
        // punti diversi - e il controllo sui ruoli dentro `taglia()` scatta
        // al primo disallineamento. Senza di lei quell'assunto sarebbe una
        // speranza scritta in un commento.
        let c = Copione::con(&[]);
        let f = Finge("x");
        for tetto in [4usize, 8, 20, 60] {
            for fondo in [2usize, 3, 6, 40] {
                for disponibili in [0u32, 60, 500, 5_000] {
                    for dove_tool in [1usize, 3, 7, 11] {
                        let mut sess = sessione(1);
                        let mut m = mondo(&c, &f, &mut sess);
                        m.sessione.misure = Misure {
                            tetto,
                            fondo,
                            disponibili,
                        };
                        m.sessione.messaggi = vec![json!({"role": "system", "content": "s"})];
                        for i in 0..24 {
                            let tool = i % dove_tool == 0;
                            m.sessione.messaggi.push(if tool {
                                json!({"role": "tool", "tool_call_id": format!("c{i}"),
                                       "content": "r".repeat(200 + i * 40)})
                            } else {
                                json!({"role": "assistant", "content": "a".repeat(200 + i * 40),
                                       "tool_calls": [{"id": format!("c{i}")}]})
                            });
                        }
                        let prima: Vec<String> = m
                            .sessione
                            .messaggi
                            .iter()
                            .map(|x| x["content"].as_str().unwrap().to_string())
                            .collect();
                        m.taglia();
                        for msg in &m.sessione.messaggi {
                            let testo = msg["content"].as_str().unwrap();
                            // Ogni riga sopravvissuta deve essere una riga di
                            // prima, intera o accorciata da quella stessa.
                            let sua = prima.iter().position(|p| {
                                p == testo
                                    || (testo.contains("[...tagliati ")
                                        && p.starts_with(&testo[..40.min(testo.len())]))
                            });
                            assert!(sua.is_some(), "una riga non viene da nessuna di prima");
                            let i = sua.unwrap();
                            if prima[i].starts_with('r') || msg["role"] == "tool" {
                                assert_eq!(msg["role"], "tool");
                                assert!(msg.get("tool_call_id").is_some(), "identificativo perso");
                            } else if msg["role"] == "assistant" {
                                assert!(msg.get("tool_calls").is_some(), "chiamate perse");
                            }
                        }
                    }
                }
            }
        }
    }

    #[tokio::test]
    async fn quel_che_si_accorcia_viene_riscritto_davvero() {
        // Il piano dice «questa riscrivila cosi'». Se chi lo applica se ne
        // dimentica, il taglio e' stato calcolato e buttato: si manda la
        // riga intera e si sfonda il contesto lo stesso, con in piu' la
        // sicurezza sbagliata di averci pensato.
        let c = Copione::con(&[]);
        let f = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&c, &f, &mut sess);
        m.sessione.misure = Misure {
            tetto: 60,
            fondo: 40,
            disponibili: 2_000,
        };
        m.sessione.messaggi = vec![
            json!({"role": "system", "content": "s"}),
            json!({"role": "tool", "tool_call_id": "c0", "content": "F".repeat(50_000)}),
        ];
        m.taglia();
        assert_eq!(
            m.sessione.messaggi.len(),
            2,
            "con due righe non c'e' niente da togliere"
        );
        let testo = m.sessione.messaggi[1]["content"].as_str().unwrap();
        assert!(
            testo.contains("[...tagliati "),
            "riscrittura persa: un taglio silenzioso fa credere che il file finisca li'"
        );
        assert!(testo.len() < 50_000);
        assert_eq!(
            m.sessione.messaggi[1]["tool_call_id"], "c0",
            "e il resto della riga resta"
        );
    }

    #[tokio::test]
    async fn si_taglia_prima_di_chiedere_non_dopo_il_rifiuto() {
        // «exceeds the available context size» e' un errore che si previene.
        let c = Copione::con(&[r#"{"choices":[{"message":{"content":"ok"}}]}"#.to_string()]);
        let f = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&c, &f, &mut sess);
        m.sessione.misure = Misure {
            tetto: 60,
            fondo: 40,
            disponibili: 400,
        };
        m.sessione.messaggi = vec![json!({"role": "system", "content": "s"})];
        for i in 0..10 {
            m.sessione
                .messaggi
                .push(json!({"role": "user", "content": format!("{i}{}", "z".repeat(4_000))}));
        }
        m.chiedi().await.expect("doveva rispondere");
        let mandati = c.mandati.lock().unwrap();
        let quanti = mandati[0]["messages"].as_array().unwrap().len();
        assert!(
            quanti < 11,
            "ne ha mandati {quanti}: non ha tagliato prima di chiedere"
        );
        assert_eq!(
            mandati[0]["messages"][0]["role"], "system",
            "la testa resta la testa"
        );
    }

    #[tokio::test]
    async fn un_cervello_muto_diventa_una_frase_non_un_panico() {
        let t = Copione::con(&[]);
        let e = Finge("x");
        let mut sess = sessione(1);
        let mut m = mondo(&t, &e, &mut sess);
        match m.chiedi().await {
            Err(motivo) => assert!(!motivo.is_empty(), "una frase, non il vuoto"),
            Ok(_) => panic!("non doveva rispondere nessuno"),
        }
    }
}
