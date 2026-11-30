//! Server RPC locale: named pipe su Windows, socket unix altrove.
//!
//! Un solo protocollo per tre consumatori: la UI di NOVA, la CLI, e — tramite
//! un ponte stdio — Claude Code, che vede le capacita' come tool MCP.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use anyhow::Result;
use nova_proto::{codes, topic_matches, CallParams, Request, Response, SubscribeParams};
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::{mpsc, Mutex, Notify};

use crate::capability::{Ctx, Registry};
use crate::config::Config;

pub struct Server {
    pub registry: Arc<Registry>,
    pub ctx: Arc<Ctx>,
    pub config: Arc<Config>,
    /// Le conversazioni aperte: il turno vive qui, non in un processo che
    /// nasce e muore a ogni messaggio.
    pub agente: crate::agente::Agente,
    /// Il vault aperto. Uno solo per computer: due conversazioni leggono la
    /// stessa memoria, e tenerne due copie vorrebbe dire rileggere mille
    /// file per sapere la stessa cosa.
    pub memoria: crate::memoria::Memoria,
    /// I Dot accesi, ognuno col suo ciclo (D382).
    pub dots: crate::dot::Dots,
    clients: AtomicUsize,
    spegnimento: Notify,
    chiuso: std::sync::atomic::AtomicBool,
}

/// Il dispositivo del portale che un collegamento sta servendo (D455).
pub(crate) struct Ospite {
    pub id: String,
    pub nome: String,
}

/// Per chi lavora un collegamento (D384).
enum Legame {
    /// Per Nova, o per la persona: come sempre.
    Nessuno,
    /// Per un Dot, che si e' presentato col suo gettone.
    Dot(String),
    /// Con un gettone che non e' di nessun Dot: non si serve.
    Sconosciuto,
}

impl Server {
    pub fn new(registry: Arc<Registry>, ctx: Arc<Ctx>, config: Arc<Config>) -> Arc<Self> {
        Arc::new(Self {
            registry,
            ctx,
            config,
            agente: crate::agente::Agente::default(),
            memoria: crate::memoria::Memoria::default(),
            dots: crate::dot::Dots::default(),
            clients: AtomicUsize::new(0),
            spegnimento: Notify::new(),
            chiuso: std::sync::atomic::AtomicBool::new(false),
        })
    }

    pub fn richiedi_spegnimento(&self) {
        self.chiuso.store(true, Ordering::SeqCst);
        self.spegnimento.notify_waiters();
    }

    pub async fn attendi_spegnimento(&self) {
        // `notify_waiters()` sveglia solo chi e' gia' registrato: fra il
        // controllo del flag e l'await c'e' una finestra in cui la notifica si
        // perde e il task resta appeso. `enable()` registra l'attesa *prima*
        // di guardare il flag, cosi' la finestra non esiste.
        let attesa = self.spegnimento.notified();
        tokio::pin!(attesa);
        attesa.as_mut().enable();
        if self.chiuso.load(Ordering::SeqCst) {
            return;
        }
        attesa.await;
    }

    // ------------------------------------------------------------ dispatch

    async fn dispatch(self: &Arc<Self>, req: Request) -> Option<Response> {
        let id = req.id.clone();
        let params = req.params.clone().unwrap_or(json!({}));

        let esito: Result<Value, (i32, String)> = match req.method.as_str() {
            // La versione del protocollo *MCP* non e' la versione del
            // protocollo di NOVA, e confonderle costa caro: un client MCP che
            // si sente rispondere «1.0» — che come versione MCP non esiste —
            // molla il collegamento senza dire niente, e il modello si ritrova
            // senza nessuno degli strumenti del demone.
            //
            // La regola — si echeggia la versione chiesta, se la conosciamo —
            // sta in `nova_mcp`, dove la usa anche il server MCP di NOVA.
            // Qui ne stava una seconda copia, e l'elenco delle versioni era
            // una costante dentro una funzione: invisibile alla prova che
            // confronta gli elenchi dei due linguaggi, cioe' proprio il
            // nascondiglio che quella prova dichiara di cercare.
            "initialize" => Ok(nova_mcp::risultato_initialize(
                params
                    .get("protocolVersion")
                    .and_then(|v| v.as_str())
                    .unwrap_or(""),
                nova_proto::SERVER_NAME,
                env!("CARGO_PKG_VERSION"),
                json!({ "tools": {}, "events": {} }),
            )),

            "ping" => Ok(json!({ "pong": nova_proto::now_ms() })),

            "capabilities/list" => Ok(json!({ "capabilities": self.registry.list() })),

            // alias MCP: cosi' Claude Code puo' collegarsi senza adattatori
            "tools/list" => {
                // Coi Dot spenti i loro strumenti non si offrono (D389).
                let mut tools = self.registry.as_mcp_tools();
                if !crate::dot_accesi::adesso().accesi {
                    tools.retain(|t| !t["name"].as_str().is_some_and(|n| n.starts_with("dot_")));
                }
                Ok(json!({ "tools": tools }))
            }

            "capabilities/call" => self.chiama(params, false).await,
            "tools/call" => self.chiama(params, true).await,

            // Un turno intero, dentro il demone. **Non e' una capacita'**, ed
            // e' una scelta: le capacita' si presentano al modello come
            // strumenti, e uno strumento «fai un turno» e' un modello che
            // chiama se stesso. Qui e' un metodo per chi sta **fuori** — il
            // guscio, la riga di comando, NOVA lato Python.
            "agente/turno" => {
                let testo = params.get("testo").and_then(|v| v.as_str()).unwrap_or("");
                let sessione = params
                    .get("sessione")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                let ricomincia = params
                    .get("nuova")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let dalla_voce = params
                    .get("voce")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                // Cio' che va in coda alla domanda senza che l'utente l'abbia
                // detto: cosa c'e' aperto nell'harness, per ora. Si attacca
                // come la postilla della voce, e come lei non si impara.
                let postilla = params
                    .get("postilla")
                    .and_then(|v| v.as_str())
                    .unwrap_or("");
                crate::agente::fai_un_turno(self, testo, sessione, ricomincia, dalla_voce, postilla)
                    .await
                    .map_err(|e| (codes::CAPABILITY_FAILED, e.to_string()))
            }

            // Cheap, e apposta: chi sta fuori deve poter scegliere la
            // strada **prima** di mandare la domanda. Vedi `agente::pronto`.
            "agente/pronto" => Ok(crate::agente::pronto(self)),

            "agente/sessioni" => Ok(json!({ "aperte": self.agente.aperte().await })),

            // I Dot (D382). Metodi per chi sta fuori — il guscio, la riga di
            // comando, le prove — e non capacita': affidare un compito a un
            // Dot dal modello verra' con uno strumento suo, quando Nova li
            // chiamera' (D381, terzo passo).
            "dot/crea" => crate::dot::crea(
                self,
                testo_di(&params, "nome"),
                testo_di(&params, "ruolo"),
                testo_di(&params, "mestiere"),
                testo_di(&params, "capo"),
            )
            .map_err(|e| (codes::INVALID_PARAMS, e)),
            "dot/elenco" => Ok(crate::dot::elenco(self)),
            "dot/affida" => crate::dot::affida(
                self,
                testo_di(&params, "nome"),
                testo_di(&params, "testo"),
                testo_di(&params, "da"),
            )
            .map(|id| json!({ "id": id }))
            .map_err(|e| (codes::INVALID_PARAMS, e)),
            "dot/stato" => crate::dot::stato(self, testo_di(&params, "nome"))
                .map_err(|e| (codes::INVALID_PARAMS, e)),
            "dot/ferma" => crate::dot::ferma(self, testo_di(&params, "nome"))
                .map(|c| json!({ "fermato": c }))
                .map_err(|e| (codes::INVALID_PARAMS, e)),

            // Il portale (D448). Metodi diretti e non capacita': chi fa
            // entrare un dispositivo che comanda il PC e' la persona, dal
            // pannello, non un modello.
            "portale/stato" => Ok(crate::portale::stato()),
            "portale/applica" => Ok(crate::portale::applica(self).await),
            "portale/abbina" => crate::portale::abbina().map_err(|e| (codes::CAPABILITY_FAILED, e)),
            "portale/suona" => crate::portale::suona(testo_di(&params, "id"), &params)
                .await
                .map_err(|e| (codes::CAPABILITY_FAILED, e)),
            "portale/dimentica" => crate::portale::dimentica(self, testo_di(&params, "id"))
                .map_err(|e| (codes::CAPABILITY_FAILED, e)),

            "agente/dimentica" => {
                let nome = params
                    .get("sessione")
                    .and_then(|v| v.as_str())
                    .unwrap_or(crate::agente::SESSIONE_PREDEFINITA);
                Ok(json!({ "dimenticata": self.agente.dimentica(nome).await }))
            }

            "daemon/status" => {
                let mut stato = json!({
                    "name": nova_proto::SERVER_NAME,
                    "version": env!("CARGO_PKG_VERSION"),
                    "protocol": nova_proto::PROTOCOL_VERSION,
                    "pid": std::process::id(),
                    "uptime_s": self.ctx.started_at.elapsed().as_secs(),
                    "endpoint": self.config.endpoint,
                    "clients": self.clients.load(Ordering::Relaxed),
                    "capabilities": self.registry.len(),
                    "children": self.ctx.supervisor.status().await,
                });
                if let Some(o) = stato.as_object_mut() {
                    // Quella che decide davvero: il livello scelto nel
                    // pannello, nel `config.json` di NOVA. Il campo di
                    // `core.json` non l'ha mai guardato nessuno, e mostrarlo
                    // qui vuol dire mostrare all'utente un livello che non e'
                    // quello applicato (D333).
                    let a = crate::permessi::autonomia(&nova_configurazione::dove::leggi());
                    let nome = nova_strumenti::guardie::Autonomia::NOMI
                        .iter()
                        .find(|(_, x)| *x == a)
                        .map_or("ask_risky", |(n, _)| *n);
                    o.insert("autonomy".into(), json!(nome));
                }
                Ok(stato)
            }

            "daemon/shutdown" => {
                self.richiedi_spegnimento();
                Ok(json!({ "stopping": true }))
            }

            // le sottoscrizioni sono gestite dal ciclo di connessione
            "events/subscribe" | "events/unsubscribe" => Ok(json!({ "ok": true })),

            altro => Err((
                codes::METHOD_NOT_FOUND,
                format!("metodo sconosciuto: {altro}"),
            )),
        };

        id.as_ref()?; // niente id = notifica: nessuna risposta
        Some(match esito {
            Ok(v) => Response::ok(id, v),
            Err((code, msg)) => Response::err(id, code, msg),
        })
    }

    /// `mcp = true` incapsula il risultato nel formato dei tool MCP.
    async fn chiama(self: &Arc<Self>, params: Value, mcp: bool) -> Result<Value, (i32, String)> {
        let richiesta: CallParams = if mcp {
            CallParams {
                name: params
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string(),
                args: params.get("arguments").cloned().unwrap_or(json!({})),
            }
        } else {
            serde_json::from_value(params)
                .map_err(|e| (codes::INVALID_PARAMS, format!("parametri non validi: {e}")))?
        };

        let cap = self.registry.get(&richiesta.name).ok_or_else(|| {
            (
                codes::METHOD_NOT_FOUND,
                format!("capacita' sconosciuta: {}", richiesta.name),
            )
        })?;

        let inizio = std::time::Instant::now();
        // Qui passa OGNI capacita': avvolgere questo punto rende
        // interrompibili tutte e 41 senza toccarne nemmeno una.
        // Le capacita' che fermano o interrogano l'interruzione sono
        // escluse: un «ferma» che si autointerrompe non fermerebbe niente.
        // «prova=true»: si dice cosa succederebbe e non si fa niente. Se la
        // capacita' non sa rispondere si rifiuta, non si esegue: un'anteprima
        // che a volte agisce davvero e' peggio che non averla.
        let in_prova = richiesta
            .args
            .get("prova")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if in_prova {
            let mut senza = richiesta.args.clone();
            if let Some(o) = senza.as_object_mut() {
                o.remove("prova");
            }
            let risposta = match cap.anteprima(senza, &self.ctx).await {
                Some(r) => r.map(|mut v| {
                    if let Some(o) = v.as_object_mut() {
                        o.insert("prova".into(), json!(true));
                        o.insert("eseguito".into(), json!(false));
                    }
                    v
                }),
                None => Err(anyhow::anyhow!(
                    "«{}» non sa dire cosa succederebbe, quindi non la eseguo in prova. \
                     Cosa fa: {}",
                    richiesta.name,
                    cap.info().description
                )),
            };
            return match risposta {
                Ok(v) if mcp => Ok(json!({
                    "content": [{ "type": "text", "text": testo_per_mcp(&v) }]
                })),
                Ok(v) => Ok(v),
                Err(e) if mcp => Ok(json!({
                    "content": [{ "type": "text", "text": format!("ERRORE: {e}") }],
                    "isError": true
                })),
                Err(e) => Err((codes::INTERNAL_ERROR, e.to_string())),
            };
        }

        // Dalla porta MCP arriva un modello — Claude Code — e un modello
        // chiede prima di fare cio' che il livello di autonomia dice di
        // chiedere (D333). Dalla porta diretta arriva la persona. Il Claude
        // di un Dot, su un collegamento legato al Dot, chiede al custode e
        // non all'utente (D384).
        if mcp {
            let permesso = match crate::agente::per_conto_di() {
                crate::agente::Chi::Nova => {
                    crate::permessi::chiedi_per_un_modello(cap.as_ref(), &richiesta.args, &self.ctx)
                        .await
                }
                crate::agente::Chi::Dot(d) => {
                    crate::permessi::per_un_dot(self, &d, cap.as_ref(), &richiesta.args).await
                }
            };
            if let Err(testo) = permesso {
                self.ctx.bus.emit(
                    "cap.negata",
                    json!({ "name": richiesta.name, "motivo": testo }),
                );
                return Ok(json!({
                    "content": [{ "type": "text", "text": testo }],
                    "isError": true
                }));
            }
        }

        crate::imparare::nota(&cap.info().name);
        let esito = if richiesta.name.starts_with("azione.") {
            cap.call(richiesta.args.clone(), &self.ctx).await
        } else {
            crate::interruzione::interrompibile(cap.call(richiesta.args.clone(), &self.ctx)).await
        };
        // Il Claude Code di un Dot passa di qui: anche i file che tocca lui
        // si vedono nell'harness (D391).
        if mcp && esito.is_ok() {
            if let crate::agente::Chi::Dot(d) = crate::agente::per_conto_di() {
                crate::dot::annota_file(self, &d, &cap.info().name, &richiesta.args);
            }
        }
        let durata = inizio.elapsed().as_millis() as u64;

        self.ctx.bus.emit(
            "cap.called",
            json!({
                "name": richiesta.name,
                "ok": esito.is_ok(),
                "ms": durata,
            }),
        );

        match esito {
            Ok(v) if mcp => Ok(json!({
                "content": [{ "type": "text", "text": testo_per_mcp(&v) }]
            })),
            Ok(v) => Ok(v),
            Err(e) if mcp => Ok(json!({
                "content": [{ "type": "text", "text": format!("ERRORE: {e}") }],
                "isError": true
            })),
            Err(e) => Err((codes::CAPABILITY_FAILED, e.to_string())),
        }
    }

    // ---------------------------------------------------------- connessioni

    async fn servi<S>(self: Arc<Self>, stream: S)
    where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Send + 'static,
    {
        // Nessuno taglia la pipe del PC: chi tiene il filo non lo tira mai.
        let (_mai, taglio) = tokio::sync::watch::channel(false);
        self.servi_finche(stream, taglio, None).await
    }

    /// Serve un collegamento finche' non si chiude o finche' qualcuno non
    /// lo taglia (D448): il portale taglia quello di un dispositivo
    /// dimenticato, e tutti quando si spegne.
    ///
    /// Tagliato, al collegamento non si scrive piu' niente da subito —
    /// nemmeno gli eventi a cui era iscritto, ne' la risposta a una richiesta
    /// ancora in corso — e non se ne legge piu' niente. Una richiesta gia' in
    /// corso finisce il suo lavoro: fermarla a meta' lascerebbe a meta' quello
    /// che stava facendo sul PC.
    ///
    /// `ospite` e' il dispositivo del portale che si sta servendo; dalla pipe
    /// del PC non c'e'. Solo un ospite puo' mandare il suo microfono
    /// (`voce/pezzo`, D455): i pezzi diventano il suo orecchio, che si
    /// chiude quando il collegamento finisce.
    pub(crate) async fn servi_finche<S>(
        self: Arc<Self>,
        stream: S,
        mut taglio: tokio::sync::watch::Receiver<bool>,
        ospite: Option<Ospite>,
    ) where
        S: tokio::io::AsyncRead + tokio::io::AsyncWrite + Send + 'static,
    {
        self.clients.fetch_add(1, Ordering::Relaxed);
        let (lettore, mut scrittore) = tokio::io::split(stream);
        let (tx, mut rx) = mpsc::channel::<String>(256);

        // un solo scrittore: risposte ed eventi passano di qui
        let scrittura = tokio::spawn(async move {
            while let Some(riga) = rx.recv().await {
                if scrittore.write_all(riga.as_bytes()).await.is_err() {
                    break;
                }
                if scrittore.write_all(b"\n").await.is_err() {
                    break;
                }
                let _ = scrittore.flush().await;
            }
        });

        let topics: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
        // Per chi lavora questo collegamento: per Nova, o per un Dot che si e'
        // presentato col suo gettone (D384).
        let mut legato = Legame::Nessuno;
        // Questo collegamento ha mandato il microfono del suo dispositivo.
        let mut ha_un_orecchio = false;
        // E allora e' anche la sua bocca (D457): la voce di NOVA per quel
        // dispositivo si scrive su questo filo.
        let mut bocca: Option<Arc<crate::bocche::Lontana>> = None;

        // inoltro degli eventi sottoscritti
        let bus_tx = tx.clone();
        let topics_bus = topics.clone();
        let mut eventi = self.ctx.bus.subscribe();
        let inoltro = tokio::spawn(async move {
            loop {
                match eventi.recv().await {
                    Ok(ev) => {
                        let interessa = {
                            let t = topics_bus.lock().await;
                            t.iter().any(|p| topic_matches(p, &ev.topic))
                        };
                        if interessa {
                            let notifica = Response::notification(
                                "event",
                                serde_json::to_value(&ev).unwrap_or(json!({})),
                            );
                            let riga = serde_json::to_string(&notifica).unwrap_or_default();
                            if bus_tx.send(riga).await.is_err() {
                                break;
                            }
                        }
                    }
                    Err(tokio::sync::broadcast::error::RecvError::Lagged(n)) => {
                        tracing::warn!(persi = n, "client lento: eventi scartati");
                    }
                    Err(_) => break,
                }
            }
        });

        // Al taglio chi scrive si ferma subito, anche se il giro qui sotto
        // e' ancora dentro una richiesta.
        let guardia = {
            let (mut taglio, scrive, inoltra) = (
                taglio.clone(),
                scrittura.abort_handle(),
                inoltro.abort_handle(),
            );
            tokio::spawn(async move {
                tagliato(&mut taglio).await;
                scrive.abort();
                inoltra.abort();
            })
        };

        let mut righe = BufReader::new(lettore).lines();
        loop {
            let riga = tokio::select! {
                r = righe.next_line() => match r {
                    Ok(Some(l)) => l,
                    _ => break,
                },
                _ = self.attendi_spegnimento() => break,
                _ = tagliato(&mut taglio) => break,
            };
            if riga.trim().is_empty() {
                continue;
            }

            let req: Request = match serde_json::from_str(&riga) {
                Ok(r) => r,
                Err(e) => {
                    let risp =
                        Response::err(None, codes::PARSE_ERROR, format!("JSON non valido: {e}"));
                    let _ = tx
                        .send(serde_json::to_string(&risp).unwrap_or_default())
                        .await;
                    continue;
                }
            };

            // Il microfono di un dispositivo (D455): dieci pezzi al secondo,
            // senza risposta. Prima di tutto il resto, e fuori dal giro delle
            // richieste: non e' una cosa che si chiede a NOVA.
            if req.method == nova_portale::voce::METODO_DEL_PEZZO {
                if let Some(o) = &ospite {
                    let vuoti = json!({});
                    let pezzo = req.params.as_ref().unwrap_or(&vuoti);
                    match nova_portale::voce::leggi_il_pezzo(pezzo) {
                        Ok(campioni) => {
                            ha_un_orecchio = true;
                            if bocca.is_none() {
                                bocca = Some(crate::bocche::apri(&o.id, &o.nome, tx.clone()));
                            }
                            // Se toglie l'eco da se' lo dice in ogni pezzo
                            // (D460).
                            let senza_eco = nova_portale::voce::toglie_l_eco(pezzo);
                            if let Some(nuovo) =
                                crate::orecchi::arriva_da(&o.id, &o.nome, &campioni, senza_eco)
                            {
                                crate::caps_voce::ascolta_anche(self.ctx.bus.clone(), nuovo);
                            }
                        }
                        Err(perche) => {
                            tracing::debug!(dispositivo = %o.nome, perche = %perche, "un pezzo di voce scartato");
                        }
                    }
                    continue;
                }
                // Dalla pipe del PC nessuno manda un microfono: la richiesta
                // prosegue e trova che il metodo non c'e'.
            }

            // Il Claude Code di un Dot dice per chi lavora prima di tutto il
            // resto: da li' in poi ogni richiesta gira per conto del Dot, col
            // suo vault e coi permessi del custode. Un gettone che non e' di
            // nessun Dot chiude il collegamento a tutto, invece di farlo
            // lavorare per Nova: un Dot che chiede all'utente non e' un Dot.
            if req.method == "mcp/per_conto_di" {
                let gettone = req
                    .params
                    .as_ref()
                    .and_then(|p| p.get("gettone"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                legato = match crate::dot::dot_del_gettone(&self, gettone) {
                    Some(nome) => Legame::Dot(nome),
                    None => {
                        tracing::warn!("un collegamento MCP con un gettone che non e' di nessun Dot");
                        Legame::Sconosciuto
                    }
                };
                if req.id.is_some() {
                    let risp = Response::ok(
                        req.id.clone(),
                        json!({ "legato": matches!(legato, Legame::Dot(_)) }),
                    );
                    let _ = tx
                        .send(serde_json::to_string(&risp).unwrap_or_default())
                        .await;
                }
                continue;
            }

            // le sottoscrizioni toccano lo stato della connessione
            if req.method == "events/subscribe" {
                let p: SubscribeParams =
                    serde_json::from_value(req.params.clone().unwrap_or(json!({})))
                        .unwrap_or(SubscribeParams { topics: vec![] });
                let mut t = topics.lock().await;
                for topic in p.topics {
                    if !t.contains(&topic) {
                        t.push(topic);
                    }
                }
                tracing::debug!(topics = ?*t, "sottoscrizione aggiornata");
            } else if req.method == "events/unsubscribe" {
                topics.lock().await.clear();
            }

            let risposta = match &legato {
                Legame::Nessuno => self.dispatch(req).await,
                Legame::Dot(nome) => {
                    crate::agente::per_conto_di_un_dot(nome.clone(), self.dispatch(req)).await
                }
                Legame::Sconosciuto => req.id.clone().map(|id| {
                    Response::err(
                        Some(id),
                        codes::DENIED,
                        "questo collegamento si e' presentato con un gettone che non e' di \
                         nessun Dot: il demone non lo serve",
                    )
                }),
            };
            if let Some(risp) = risposta {
                let riga = serde_json::to_string(&risp).unwrap_or_default();
                if tx.send(riga).await.is_err() {
                    break;
                }
            }
        }

        // Il dispositivo che mandava il suo microfono se n'e' andato: il
        // suo orecchio si chiude, e il ciclo che lo ascoltava finisce.
        if let (true, Some(o)) = (ha_un_orecchio, &ospite) {
            crate::orecchi::chiudi(&o.id);
        }
        // La bocca lascia andare il filo prima che lo si aspetti: se no chi
        // la tiene ancora in mano terrebbe aperto il collegamento.
        if let Some(b) = &bocca {
            crate::bocche::chiudi(b);
        }
        drop(tx);
        guardia.abort();
        inoltro.abort();
        let _ = scrittura.await;
        self.clients.fetch_sub(1, Ordering::Relaxed);
        tracing::debug!("client disconnesso");
    }

    // ------------------------------------------------------------- ascolto

    /// Prende l'indirizzo e ascolta: [`prendi`], poi [`Server::ascolta`].
    pub async fn listen(self: Arc<Self>) -> Result<()> {
        let presa = prendi(&self.config.endpoint)?;
        self.ascolta(presa).await
    }

    #[cfg(windows)]
    pub async fn ascolta(self: Arc<Self>, presa: Presa) -> Result<()> {
        use tokio::net::windows::named_pipe::ServerOptions;

        let nome = presa.endpoint;
        let mut server = presa.pipe;
        tracing::info!(endpoint = %nome, "in ascolto");

        loop {
            tokio::select! {
                esito = server.connect() => {
                    // Un client che si connette e si stacca subito fa fallire
                    // connect(): non e' un motivo per chiudere bottega.
                    if let Err(e) = esito {
                        tracing::warn!(errore = %e, "connessione non riuscita, proseguo");
                        server = match ServerOptions::new().create(&nome) {
                            Ok(s) => s,
                            Err(e) => {
                                tracing::error!(errore = %e, "impossibile ricreare la pipe");
                                return Err(e.into());
                            }
                        };
                        continue;
                    }
                    let connesso = server;
                    server = ServerOptions::new().create(&nome)?;
                    let me = self.clone();
                    tokio::spawn(async move { me.servi(connesso).await });
                }
                _ = self.attendi_spegnimento() => break,
            }
        }
        Ok(())
    }

    #[cfg(not(windows))]
    pub async fn ascolta(self: Arc<Self>, presa: Presa) -> Result<()> {
        let percorso = presa.endpoint;
        let listener = presa.socket;
        tracing::info!(endpoint = %percorso, "in ascolto");

        loop {
            tokio::select! {
                esito = listener.accept() => {
                    let (stream, _) = match esito {
                        Ok(v) => v,
                        Err(e) => {
                            tracing::warn!(errore = %e, "accept fallita, proseguo");
                            continue;
                        }
                    };
                    let me = self.clone();
                    tokio::spawn(async move { me.servi(stream).await });
                }
                _ = self.attendi_spegnimento() => break,
            }
        }
        let _ = std::fs::remove_file(&percorso);
        Ok(())
    }
}

/// L'indirizzo del demone, preso: finche' c'e', un secondo demone non lo
/// prende (D413).
///
/// Il 13 ottobre il guscio ha acceso due demoni insieme, e il secondo e'
/// rimasto vivo: prima di provare ad ascoltare aveva gia' acceso i Dot, che
/// avrebbero fatto due volte gli stessi compiti. Per questo l'indirizzo si
/// prende **per primo**, prima di costruire il demone e di accendere
/// qualunque cosa: chi non lo prende se ne va subito.
pub struct Presa {
    endpoint: String,
    #[cfg(windows)]
    pipe: tokio::net::windows::named_pipe::NamedPipeServer,
    #[cfg(not(windows))]
    socket: tokio::net::UnixListener,
    /// La serratura accanto al socket: chi la tiene e' il demone. La toglie
    /// il sistema quando il processo finisce, anche se muore male.
    #[cfg(not(windows))]
    _serratura: std::fs::File,
}

/// Cosa dice un demone che trova l'indirizzo gia' preso.
pub fn gia_preso(endpoint: &str) -> String {
    format!("un altro demone di NOVA e' gia' in ascolto su {endpoint}: questo si ferma")
}

/// Prende l'indirizzo, o dice che e' gia' di un altro demone.
///
/// Su Windows la pipe si crea come **prima istanza**: se c'e' gia', Windows
/// nega l'accesso. Su Linux e macOS prima il demone nuovo toglieva comunque il
/// socket, e quello vecchio restava acceso e sordo.
#[cfg(windows)]
pub fn prendi(endpoint: &str) -> Result<Presa> {
    use tokio::net::windows::named_pipe::ServerOptions;
    match ServerOptions::new().first_pipe_instance(true).create(endpoint) {
        Ok(pipe) => Ok(Presa { endpoint: endpoint.to_string(), pipe }),
        Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            Err(anyhow::anyhow!(gia_preso(endpoint)))
        }
        Err(e) => Err(e.into()),
    }
}

/// Vedi la versione di Windows. Qui il socket da solo non basta: due
/// demoni accesi nello stesso istante vedrebbero tutti e due un socket morto,
/// e il secondo toglierebbe quello appena fatto dal primo. Decide una
/// serratura (`flock`) su `<indirizzo>.lock`, che il sistema toglie quando il
/// processo finisce.
#[cfg(not(windows))]
pub fn prendi(endpoint: &str) -> Result<Presa> {
    use std::os::unix::io::AsRawFd;
    if let Some(dir) = std::path::Path::new(endpoint).parent() {
        std::fs::create_dir_all(dir).ok();
    }
    let serratura = std::fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(format!("{endpoint}.lock"))?;
    // SAFETY: un descrittore valido, di un file aperto qui e tenuto in vita
    // dalla Presa.
    if unsafe { libc::flock(serratura.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        return Err(anyhow::anyhow!(gia_preso(endpoint)));
    }
    let _ = std::fs::remove_file(endpoint);
    let socket = tokio::net::UnixListener::bind(endpoint)?;
    Ok(Presa { endpoint: endpoint.to_string(), socket, _serratura: serratura })
}

/// Il risultato di una capacita' come lo legge un cervello via MCP.
///
/// Un testo **resta testo**. Prima passava tutto da `to_string_pretty`, e
/// una stringa serializzata in JSON e' una stringa tra virgolette con gli a
/// capo scritti `\n`: la tabella dei processi arrivava a Claude Code come
/// una riga sola, e la risposta dello sportello dei permessi — che Claude
/// Code deve leggere come JSON — arrivava come una stringa che *contiene*
/// JSON, cioe' illeggibile. Il turno del demone non se ne accorgeva, perche'
/// la stessa distinzione l'aveva gia' fatta in `MondoVero::esegui`: il buco
/// era solo sulla porta da cui entra Claude Code.
/// Aspetta che un collegamento venga tagliato. Se chi tiene il filo se ne
/// va senza tirarlo, non lo tirera' piu' nessuno: si aspetta per sempre.
async fn tagliato(taglio: &mut tokio::sync::watch::Receiver<bool>) {
    if taglio.wait_for(|t| *t).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// Un parametro di testo, o vuoto.
fn testo_di<'a>(params: &'a Value, chiave: &str) -> &'a str {
    params.get(chiave).and_then(Value::as_str).unwrap_or("")
}

pub fn testo_per_mcp(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        altro => serde_json::to_string_pretty(altro).unwrap_or_else(|_| altro.to_string()),
    }
}

#[cfg(test)]
mod prove {

    #[cfg(not(windows))]
    #[tokio::test]
    async fn l_indirizzo_preso_non_lo_prende_un_secondo_demone() {
        // D413: il secondo demone toglieva il socket del primo e ci si
        // metteva lui; il primo restava acceso e sordo.
        let dir = std::env::temp_dir().join(format!("nova-presa-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let ep = dir.join("nova.sock").to_string_lossy().into_owned();
        let primo = super::prendi(&ep).unwrap();
        let secondo = super::prendi(&ep);
        assert!(secondo.is_err(), "il secondo l'ha preso");
        assert!(secondo.err().unwrap().to_string().contains("e' gia' in ascolto"));
        assert!(std::os::unix::net::UnixStream::connect(&ep).is_ok(), "il primo risponde ancora");
        drop(primo);
        // Il socket di un demone finito resta sul disco: il prossimo lo riprende.
        assert!(std::path::Path::new(&ep).exists());
        assert!(super::prendi(&ep).is_ok(), "un demone finito non tiene l'indirizzo");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn l_indirizzo_preso_non_lo_prende_un_secondo_demone() {
        // D413: su Windows il secondo demone se ne accorgeva solo dopo aver
        // acceso i Dot; adesso prendere la pipe e' la prima cosa.
        let ep = format!(r"\\.\pipe\nova-presa-{}", std::process::id());
        let primo = super::prendi(&ep).unwrap();
        let secondo = super::prendi(&ep);
        assert!(secondo.is_err(), "il secondo l'ha presa");
        assert!(secondo.err().unwrap().to_string().contains("e' gia' in ascolto"));
        drop(primo);
        assert!(super::prendi(&ep).is_ok(), "una pipe lasciata si riprende");
    }

    #[test]
    fn un_testo_arriva_a_claude_come_testo_non_come_json() {
        // La tabella dei processi arrivava come una riga sola tra virgolette,
        // con gli a capo scritti «\n».
        assert_eq!(
            testo_per_mcp(&json!("riga uno\nriga due")),
            "riga uno\nriga due"
        );
        // E cio' che e' un oggetto resta un oggetto leggibile.
        let o = testo_per_mcp(&json!({"a": 1}));
        assert!(o.contains("\"a\": 1"), "{o}");
    }
    use super::*;

    fn demone() -> Arc<Server> {
        crate::build(Config::default()).expect("il demone si costruisce")
    }

    async fn chiedi(metodo: &str, params: Value) -> Value {
        let r = demone()
            .dispatch(Request {
                jsonrpc: "2.0".into(),
                id: Some(json!(1)),
                method: metodo.to_string(),
                params: Some(params),
            })
            .await
            .expect("con un id si risponde sempre");
        serde_json::to_value(r).expect("la risposta e' JSON")
    }

    #[tokio::test]
    async fn initialize_echeggia_la_versione_che_il_client_ha_chiesto() {
        // Il demone risponde a client MCP veri: rispondere una versione che
        // non hanno nominato e' il modo di farli andare via in silenzio.
        for v in nova_mcp::VERSIONI_NOTE {
            let r = chiedi("initialize", json!({ "protocolVersion": v })).await;
            assert_eq!(r["result"]["protocolVersion"], v);
        }
    }

    #[tokio::test]
    async fn e_se_non_la_conosce_dichiara_la_sua() {
        let r = chiedi("initialize", json!({ "protocolVersion": "1.0" })).await;
        assert_eq!(r["result"]["protocolVersion"], nova_mcp::PROTOCOLLO);
        let r = chiedi("initialize", json!({})).await;
        assert_eq!(r["result"]["protocolVersion"], nova_mcp::PROTOCOLLO);
    }

    #[tokio::test]
    async fn il_demone_dice_anche_gli_eventi_fra_le_sue_capacita() {
        // Il demone non e' solo un server MCP: e' anche il bus. Se le
        // capacita' dichiarate diventassero quelle di `nova_mcp`, chi si
        // collega per ascoltare gli eventi non saprebbe di poterlo fare.
        let r = chiedi("initialize", json!({})).await;
        assert!(r["result"]["capabilities"]["tools"].is_object());
        assert!(r["result"]["capabilities"]["events"].is_object());
        assert_eq!(r["result"]["serverInfo"]["name"], nova_proto::SERVER_NAME);
    }

    #[tokio::test]
    async fn a_una_notifica_non_si_risponde_mai() {
        let niente = demone()
            .dispatch(Request {
                jsonrpc: "2.0".into(),
                id: None,
                method: "mai_sentito".into(),
                params: None,
            })
            .await;
        assert!(niente.is_none(), "risposto a chi non aspettava risposta");
    }
}
