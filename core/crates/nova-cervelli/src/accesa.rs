//! Una CLI che resta accesa fra un turno e l'altro (D462).
//!
//! Una CLI lanciata una volta per domanda paga ogni volta l'avvio: l'11
//! dicembre 2026, sul PC di sviluppo, Antigravity ci metteva da sei a sette
//! secondi a rispondere «ok», con qualunque modello, e NOVA intorno meno di
//! uno. Lo stesso programma sa restare acceso: gli si scrive una riga di
//! JSON per domanda su stdin, e su stdout racconta il turno a eventi. Cosi'
//! la stessa domanda scende a poco piu' di quattro secondi, e la
//! conversazione la tiene lui.
//!
//! Qui c'e' solo la lingua che si parla con lei, senza processi: la riga
//! che si scrive, gli eventi che si leggono, e cosa mandarle di una
//! conversazione che in parte ha gia' visto. Chi la accende, la spegne e la
//! aspetta e' `nova_core::cli_accesa`.
//!
//! La lingua e' quella di Antigravity (`agy --input-format stream-json
//! --output-format stream-json`, versione 1.5.20), letta dal programma
//! stesso: in ingresso `{"event":"user","message":{"role":"user",
//! "content":"..."}}`; in uscita `init` quando e' pronta, `step_update` coi
//! pezzi di testo man mano, e `result` alla fine del turno, con la risposta
//! intera o l'errore.

use crate::Messaggio;
use serde_json::{json, Value};

/// La riga da scrivere alla CLI per una domanda, con l'a capo in fondo.
pub fn riga(domanda: &str) -> String {
    let mut r = json!({
        "event": "user",
        "message": { "role": "user", "content": domanda },
    })
    .to_string();
    r.push('\n');
    r
}

/// Quello che la CLI dice con una riga.
#[derive(Debug, Clone, PartialEq)]
pub enum Evento {
    /// E' accesa e aspetta una domanda.
    Pronta,
    /// Un pezzo della risposta, mentre la scrive.
    Pezzo(String),
    /// Il turno e' finito: la risposta intera, o perche' non c'e'.
    Fine(Result<String, String>),
    /// Una riga che non serve a chi aspetta la risposta: un passo che non e'
    /// testo, un avviso, una riga che non e' JSON.
    Altro,
}

/// Legge una riga dello stdout della CLI.
pub fn leggi(riga: &str) -> Evento {
    let Ok(v) = serde_json::from_str::<Value>(riga.trim()) else {
        return Evento::Altro;
    };
    match v.get("event").and_then(Value::as_str) {
        Some("init") => Evento::Pronta,
        Some("step_update") => {
            let p = &v["step_update"];
            let testo = p.get("text_delta").and_then(Value::as_str).unwrap_or("");
            if p.get("step_type").and_then(Value::as_str) == Some("agent_response")
                && !testo.is_empty()
            {
                Evento::Pezzo(testo.to_string())
            } else {
                Evento::Altro
            }
        }
        Some("result") => {
            let r = &v["result"];
            let testo = |k: &str| r.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            if r.get("status").and_then(Value::as_str) == Some("SUCCESS") {
                Evento::Fine(Ok(testo("response")))
            } else {
                let errore = testo("error");
                Evento::Fine(Err(if errore.is_empty() {
                    format!("stato {}", testo("status"))
                } else {
                    errore
                }))
            }
        }
        _ => Evento::Altro,
    }
}

/// Cosa mandare alla CLI accesa, che della conversazione ha gia' visto i
/// primi `visti` messaggi (zero: e' appena partita).
///
/// - Appena partita riceve quello che riceverebbe lanciata da zero: le
///   istruzioni e gli ultimi scambi ([`crate::cli::prompt_completo`]).
/// - Se di nuovo c'e' solo la domanda dell'utente, riceve quella e basta: il
///   resto lo sa.
/// - Se nel frattempo ha risposto qualcun altro (un gradino piu' su, una
///   delega), riceve anche quegli scambi, marcati come nel prompt intero,
///   senza le istruzioni: cosi' il filo resta uno.
///
/// Torna vuoto se non c'e' niente di nuovo da dirle.
pub fn da_mandare(messaggi: &[Messaggio], visti: usize) -> String {
    if visti == 0 {
        return crate::cli::prompt_completo(messaggi, "");
    }
    let nuovi: Vec<&Messaggio> = messaggi
        .iter()
        .skip(visti)
        .filter(|m| (m.ruolo == "user" || m.ruolo == "assistant") && !m.contenuto.trim().is_empty())
        .collect();
    match nuovi.as_slice() {
        [] => String::new(),
        [sola] if sola.ruolo == "user" => sola.contenuto.trim().to_string(),
        _ => nuovi
            .iter()
            .map(|m| {
                let chi = if m.ruolo == "user" {
                    "UTENTE"
                } else {
                    "ASSISTENTE"
                };
                format!("{chi}: {}", m.contenuto.trim())
            })
            .collect::<Vec<_>>()
            .join("\n\n"),
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    fn m(ruolo: &str, contenuto: &str) -> Messaggio {
        Messaggio {
            ruolo: ruolo.to_string(),
            contenuto: contenuto.to_string(),
        }
    }

    #[test]
    fn la_domanda_parte_come_una_riga_sola_di_json() {
        let r = riga("che ore sono?\n\"adesso\"");
        assert!(r.ends_with('\n'));
        assert_eq!(
            r.matches('\n').count(),
            1,
            "l'a capo della domanda non spezza la riga"
        );
        let v: Value = serde_json::from_str(r.trim()).unwrap();
        assert_eq!(v["event"], "user");
        assert_eq!(v["message"]["role"], "user");
        assert_eq!(v["message"]["content"], "che ore sono?\n\"adesso\"");
    }

    /// Le righe sono quelle che Antigravity 1.5.20 ha scritto davvero l'11
    /// dicembre 2026, accorciate.
    #[test]
    fn gli_eventi_di_antigravity_si_leggono() {
        assert_eq!(
            leggi(
                r#"{"event":"init","conversation_id":"ebf64ad7","init":{"cwd":"C:\\x","tools":["a"]}}"#
            ),
            Evento::Pronta
        );
        assert_eq!(
            leggi(
                r#"{"event":"step_update","step_update":{"conversation_id":"e","step_index":0,"state":"DONE","step_type":"user_input"}}"#
            ),
            Evento::Altro
        );
        assert_eq!(
            leggi(
                r#"{"event":"step_update","step_update":{"step_index":1,"state":"ACTIVE","step_type":"agent_response","text_delta":"ok"}}"#
            ),
            Evento::Pezzo("ok".into())
        );
        assert_eq!(
            leggi(
                r#"{"event":"result","result":{"conversation_id":"e","status":"SUCCESS","response":"ok\n","duration_seconds":4.8,"num_turns":1}}"#
            ),
            Evento::Fine(Ok("ok\n".into()))
        );
        assert_eq!(
            leggi(
                r#"{"event":"result","result":{"status":"ERROR","response":"","error":"stream input message is missing the \"event\" field"}}"#
            ),
            Evento::Fine(Err(
                "stream input message is missing the \"event\" field".into()
            ))
        );
        // Un errore senza testo dice almeno lo stato; una riga che non e'
        // JSON, o un evento che non si conosce, non e' la fine del turno.
        assert_eq!(
            leggi(r#"{"event":"result","result":{"status":"CANCELLED"}}"#),
            Evento::Fine(Err("stato CANCELLED".into()))
        );
        assert_eq!(
            leggi("warning: ignoring unsupported stream input message event \"x\""),
            Evento::Altro
        );
        assert_eq!(leggi(r#"{"event":"domani"}"#), Evento::Altro);
        assert_eq!(leggi(""), Evento::Altro);
    }

    #[test]
    fn appena_partita_riceve_tutto_e_poi_solo_quello_che_non_ha_visto() {
        let mut c = vec![m("system", "Sei NOVA."), m("user", "che ore sono?")];
        // Appena partita: come lanciata da zero.
        assert_eq!(da_mandare(&c, 0), crate::cli::prompt_completo(&c, ""));
        assert!(da_mandare(&c, 0).starts_with("Sei NOVA."));
        // Ha visto quei due e la sua risposta: della domanda dopo riceve
        // la domanda e basta, senza istruzioni e senza marca.
        c.push(m("assistant", "Le tre."));
        c.push(m("user", "  e domani piove?  "));
        assert_eq!(da_mandare(&c, 3), "e domani piove?");
        // Niente di nuovo, niente da mandare.
        assert_eq!(da_mandare(&c, 4), "");
        assert_eq!(da_mandare(&c, 9), "");
        // Alla domanda dopo ha risposto un altro gradino: lo scambio che
        // non ha visto le arriva marcato, con la domanda nuova in fondo.
        c.push(m("assistant", "Si', dal pomeriggio."));
        c.push(m("user", "allora prendo l'ombrello"));
        assert_eq!(
            da_mandare(&c, 3),
            "UTENTE: e domani piove?\n\nASSISTENTE: Si', dal pomeriggio.\n\nUTENTE: allora prendo l'ombrello"
        );
        assert!(!da_mandare(&c, 3).contains("Sei NOVA."));
    }
}
