# test/

Per ogni suite di test di NOVA: cosa controlla, come si lancia e cosa serve per farla girare.

Le prove stanno in [`prove/`](../prove/README.md), divise per cosa serve a farle girare, e le prove del core Rust stanno dentro i crate. Questo è l'indice di tutte. Lo tiene allineato `prove/progetto/test_documentazione.py`: una prova nuova che non compare qui fa rosso.

## Le regole comuni

- **Uscita 0** vuol dire passata, **1** rossa, **2** «qui non si può fare», per esempio perché manca un binario o una macchina vera. Il 2 non è un fallimento.
- Ogni prova Python è un programma, non un caso di `pytest`: si lancia da sola e stampa cosa controlla.
- Si fanno girare **dopo** `git add`, così vedono i file come li vedrà la CI.
- **Una prova non scrive nei dati di chi la lancia.** NOVA scrive in APPDATA e nella cartella dell'utente (il registro delle azioni, i guasti, il fascicolo in Documenti): una prova che arriva a quei file si fa prima una casa finta, spostando APPDATA, LOCALAPPDATA, HOME, USERPROFILE e XDG_* su una cartella temporanea prima di importare `nova`. Prima di spostarla tiene dove sono PYTHONUSERBASE, CARGO_HOME e RUSTUP_HOME: su Windows i pacchetti Python dell'utente stanno in APPDATA, e i processi che la prova accende non li troverebbero. Lo controlla `prove/progetto/test_prove_in_casa_loro.py` (D393).

```bash
python prove/nova/test_taglio.py                    # una sola
for f in prove/*/test_*.py; do python "$f"; done    # tutte
cd core && cargo test --workspace                   # le prove del core Rust
```

## Le prove del core Rust

I crate in `core/crates/` hanno le loro prove di unità, dentro i file sorgente (`#[cfg(test)]`) o in `tests/`: tutti tranne `novad`, che è solo il punto d'ingresso del demone e si prova acceso, da `prove/demone/`. Girano con `cargo test`, senza macchine speciali. I crate con un **banco** (la feature `banco`, binari `banco-*`) lo espongono alle prove gemelle Python, che lo confrontano con la versione Python sugli stessi casi.

Le prove del recinto di Windows (`nova-platform` e `nova-core`, solo `cfg(windows)`) toccano il PC davvero: registrano il profilo `nova.recinto`, creano cartelle nella radice del disco e le tolgono, e non chiedono amministratore. Quelle che aspettano un rifiuto di Windows si saltano da amministratore, come sul runner della CI. Una cosa non si automatizza: il passo da amministratore, perche' la conferma di Windows non la clicca nessun programma (vedi sotto, «Fuori dalle suite»).

## Dove girano in CI

`.github/workflows/ci.yml`, a ogni push:

| job | dove | cosa fa |
|---|---|---|
| `rust` | Windows | `cargo fmt --check`, `cargo clippy`, `cargo test` |
| `python` | Windows, Python 3.10–3.13 | tutte le `prove/*/test_*.py` |
| `gemelli` | Ubuntu | costruisce i banchi e `novad`, poi le prove gemelle e quelle del demone |
| `altrove` | Ubuntu e macOS | `cargo test --workspace` tranne il guscio, e le prove Python |
| `niente-dati-personali` | Ubuntu | nessun dato personale nei file tracciati |

`.github/workflows/release.yml` compila i binari per Windows quando si pubblica un tag, o a mano.

## Fuori dalle suite

- **Il passo da amministratore** (D367), a mano, con una configurazione di prova: `novad --recinto --prepara` (chiede la conferma di Windows e apre `C:\Users` e le cartelle di strumenti degli amministratori), poi `python prove/demone/test_demone_recinto_strumenti.py` e `python prove/demone/test_demone_recinto.py`, poi `novad --recinto --togli` (altra conferma). Alla fine `C:\Users`, `Temp`, `Python313` e `nodejs` non devono avere piu' voci del contenitore.
- **La suite intera da amministratore** (D369), ogni volta che si tocca il recinto di Windows: `cargo test` e tutte le `prove/*/test_*.py` da un terminale elevato, oltre al giro da utente normale. Solo da amministratore girano `test_demone_elevato.py` e `test_demone_recinto_strumenti.py`; da utente normale escono 2.
- **Il giudizio con un modello vero** (D371): con un llama-server acceso, `NOVA_GIUDIZIO_URL=http://127.0.0.1:8499 cargo test -p nova-core --lib giudizio_casa -- --ignored --nocapture`. Stampa i giudizi di tre domande e pretende che la capitale d'Italia sia Roma; le altre prove di `giudizio_casa` usano un llama-server finto e girano sempre.
- `misure/`: i banchi di prestazione, lanciati a mano sul PC con la scheda video.
- `attrezzi/`: gli script lanciati a mano, compresi i giri di mutazione con cui si verifica che un banco gemello guardi davvero.

## `prove/progetto/`: 33 prove

Cosa serve: niente: guardano il repository stesso. Solo `test_harness_vivo.py` e `test_markdown.py` vogliono anche node, e senza escono 2.

| prova | cosa controlla |
|---|---|
| `test_attesa.py` | Trenta secondi fermi sembrano un programma rotto. |
| `test_binari.py` | Di cosa e' fatto NOVA sta scritto in un posto solo, e tutti leggono quello. |
| `test_conto_shell.py` | Quanti strumenti di NOVA poggiano ancora su una shell: contati, non detti. |
| `test_cosa_serve_da_fuori.py` | Quello che NOVA chiede al mondo fuori, e cosa dice quando non c'e'. |
| `test_crate_attaccati.py` | Ogni crate o lo esegue qualcuno, o dichiara perche' no. |
| `test_dipendenze.py` | Ogni pacchetto che il codice importa deve stare in requirements.txt. |
| `test_documentazione.py` | La documentazione si scolla un pezzo per volta, non tutta insieme. |
| `test_dove_stanno_i_dati.py` | La mappa dei dati non deve tacere su niente, ne' inventare niente. |
| `test_elenchi_gemelli.py` | Ogni elenco dichiarato in Rust ha un gemello in Python, e si confronta. |
| `test_guardie_predefinite.py` | Le guardie sono un elenco solo, e non ne esiste un secondo. |
| `test_harness_dot.py` | I Dot nell'harness, guardando la pagina (D391, D392): ogni capacita' che la pagina chiede passa dall'elenco del guscio ed esiste nel demone, la vista e' solo della persona; la vista, il bottone e il posto delle schede ci sono; le schede dei Dot non si ricordano e non vanno con la domanda a NOVA; chi scrive da li' non dice chi e' (lo dice il demone: Nova); come Teams, prima le chat (con te, i gruppi coi loro interni, fra di loro, dove scrivi anche tu), e quello che si e' visto ricordato senza rompersi; ogni frase ha la sua traduzione, compresi i mestieri e le frasi di chi non prende compiti, letti dal codice del demone (`nova_dot::Mestiere`, D396); nei passi di un compito le domande dei Dot e del capo con la risposta, i messaggi alla chat e il voto (D419); le risposte ai colleghi, le attese a vicenda, la posta letta e l'attesa della scheda video (D421, D423), coi PID (D425); le domande all'utente e com'e' finita (D427); un Dot che aspetta la tua risposta: la scheda lo dice, il bottone principale e' il messaggio, e un affida che era la risposta lo dice (D429). |
| `test_harness_vivo.py` | La cartella dal vivo e i pezzi coperti nell'harness (D418): i conti di `ui/vivo.js`, con node (cosa e' nato o cambiato, le cartelle con dentro un segno, i segni che scadono dopo dieci minuti, chi lavora in quale cartella, l'ultimo file scritto per «segui»); la pagina rilegge solo quello che e' aperto, a finestra visibile, con «segui» spento di serie; i pezzi coperti si decidono con due pulsanti e restano solo della persona; il demone da' la data di ogni voce e la cartella di progetti e compiti; ogni frase nuova ha la sua traduzione. Senza node esce 2. |
| `test_impostazioni.py` | Il pannello deve saper aggiungere, non solo scegliere; nella scheda Cervello si spuntano i motori e si scelgono tre voci, la consigliata le rimette, e si scrive solo con «Conferma», che il guscio ricontrolla, con le frasi anche in inglese (D379, D390); la scheda Portale accende, abbina e dimentica, e il nome di un dispositivo entra come testo (D448). |
| `test_installer.py` | L'installer chiede quattro cose, e scrive solo valori che qualcuno legge. |
| `test_markdown.py` | Il markdown di NOVA (`ui/markdown.js`) e le chat dei Dot che lo usano (D428), con node: una tabella vera di un Dot diventa una tabella, col titolo, il grassetto e le colonne giuste; l'HTML scritto da chi scrive resta testo, anche nella tabella e nel codice; una riga con le barre e un separatore di colonne diverse non e' una tabella; `ui/dot.js` passa da `rendi` per i messaggi, il testo dei compiti e gli esiti, e le tabelle hanno il loro stile. Senza node esce 2. |
| `test_niente_cresce_per_sempre.py` | Nessun diario di NOVA puo' crescere per sempre. |
| `test_niente_dati_personali.py` | Niente dati personali nel repository: chiavi, percorsi `C:\Users\...` e il nome di chi ha la macchina («PC di» e un nome). |
| `test_niente_due_volte.py` | Una costante pubblica vive in un crate solo, o e' dichiarato perche' no. |
| `test_niente_finestre.py` | NOVA lavora dietro, non davanti: nessun processo apre una console. |
| `test_nomi_degli_strumenti.py` | Ogni strumento nominato deve esistere, e col nome giusto. |
| `test_nomi_strumenti.py` | I nomi degli strumenti nel prompt devono esistere davvero. |
| `test_orb.py` | L'orb di Gio (D380): ogni stato che chiede il bus (dal D449 in `nova_proto::vista`), l'orb sul desktop, la chat, l'harness e la legenda esiste, il bifrost non c'e' piu', e l'icona e' un PNG con l'alfa e un .ico a piu' misure. |
| `test_tablet.py` | NOVA su un altro dispositivo (D449): il programma del tablet (`core/tablet`) sta fuori dal workspace e usa `nova-portale` e `nova-proto`; la finestra apre `tablet.html` fra le pagine del guscio; la pagina chiede solo comandi che ci sono e sente solo canali che qualcuno manda; un invito aperto da fuori non abbina da solo; quello che si scrive entra come testo; la pagina sta ferma sullo schermo, in orizzontale l'orb sta di fianco, e aperta gia' collegata non dice «cerco il PC» (D450); l'orb si regola da solo su quanti pixel disegnare, con la regola provata con node sui numeri misurati sul tablet (D451); la finestra fa da schermata di casa a tutto schermo, lo script `prepara.sh` spegne senza cancellare e non tocca cio' che serve, sullo schermo c'e' solo l'orb e a riposo e' a riposo, e un capo che sparisce si nota (D452); il disegno leggero dell'orb cambia solo i passi, gli strati e l'onda d'urto, senza richieste e' quello pieno e sul PC non lo chiede nessuno, e l'orb acceso in un browser finto scende anche quando ogni fotogramma dura piu' di mezzo secondo (D453, con node); a riposo l'orb disegna ogni fotogramma, come da sveglio (D454, con node); il microfono del tablet in Rust con la libreria del PC, il permesso (manifesto, finestra, `prepara.sh`), aperto a filo teso e chiuso a filo caduto, e sul PC un microfono accettato solo da un dispositivo del portale, ascoltato con la regola del microfono del PC, con la conversazione di un orecchio solo (D455); su Android la libreria del C++ collegata, e lo script `controlla_apk.sh` che si legge e senza APK non dice che va bene (D456); la voce verso il dispositivo scritta solo sul suo filo, suonata dal programma senza passare dalla pagina, la bocca che nasce con l'orecchio, e la voce che esce dal dispositivo che ha la conversazione finche' e' aperta (D457); dal dispositivo la conversazione dal vivo non e' interrompibile, e il suo orecchio tace finche' la sua bocca suona (D458); ogni stato dell'orb ha le sue parole; le frasi ci sono anche in inglese. Il programma si costruisce a parte: `cd core/tablet && cargo tauri android build --apk --target aarch64 --debug --split-per-abi`, con `ANDROID_HOME` e `NDK_HOME`; prima di installarlo, `sh core/tablet/controlla_apk.sh` sull'APK: la CI non ha l'NDK e non lo fa. |
| `test_pannello_e_configurazione.py` | Il pannello scrive dove Python legge davvero. |
| `test_ponte_col_guscio.py` | Il ponte fra la pagina e il guscio regge da tutte e due le parti. |
| `test_primi_minuti.py` | «Cosa le chiedo?» e' la prima domanda, e non e' «come funziona». |
| `test_prove_ordinate.py` | Le prove stanno in una cartella, e ogni cartella dice cosa serve per girarci. |
| `test_python_minimo.py` | CMP-5. «Python 3.10 o superiore» e' una promessa: che sia vera. |
| `test_prove_in_casa_loro.py` | Le prove di `prove/nova/` e `prove/gemelli/` girano una per una con tutte le cartelle di casa puntate su una cartella vuota, e la lasciano vuota: nessuna scrive nei dati di chi la lancia. E passano anche cosi', cioe' non dipendono dalla configurazione di chi le lancia (D393). Cargo, rustup e i pacchetti Python dell'utente restano dove sono. Poi guarda nel codice che chi si sposta la casa da solo tenga i pacchetti dove sono, e che nessuna prova accenda la finestra vera di NOVA: chi apre un documento sostituisce `apri_se_serve` (con la casa finta, il demone della finestra restava acceso al posto di quello dell'utente). Circa 30 secondi. |
| `test_readme.py` | Il README dice numeri: che siano quelli veri. |
| `test_stringhe_senza_buchi.py` | Nessuna stringa con dentro l'indentazione della riga dopo. |
| `test_una_porta.py` | Di interfacce ce n'e' una, e si sa qual e'. |
| `test_versione.py` | Un numero di versione solo, in tre file. |

## `prove/nova/`: 41 prove

Cosa serve: niente: puro Python, la prima versione di NOVA.

| prova | cosa controlla |
|---|---|
| `test_anteprime.py` | La conferma deve dire *cosa* sta per fare, in italiano. |
| `test_automazioni.py` | Le automazioni: nascono solo se girano, e diventano strumenti veri. |
| `test_avvio_cervello.py` | Le due condizioni perche' una conversazione nuova possa esistere. |
| `test_avvio_veloce.py` | Accendere NOVA non deve costare piu' del necessario. |
| `test_catalogo.py` | Senza scheda video non si scarica un modello che non si potra' usare. |
| `test_categorie.py` | Verifica la regola strutturale: certe categorie salgono da sole. |
| `test_cerca.py` | Cercare e leggere il web senza aprire una finestra. |
| `test_configurazione_non_perde_niente.py` | Tutto cio' che si salva si rilegge. Dal D410 salvare scrive anche la copia buona, uguale al file, nella cartella che guarda il demone. |
| `test_core_client_riprova.py` | Il client del demone aspetta e riprova se la pipe e' occupata, per un secondo d'orologio anche quando le pause durano piu' del chiesto, e poi lo dice; non riprova se la pipe non c'e' (D368). |
| `test_dati.py` | «Dove sono i miei dati?» e' una domanda di fiducia. |
| `test_diario_del_turno.py` | Un turno che comincia si vede, e un attributo inventato non passa. |
| `test_figure.py` | Quali immagini entrano nella conversazione, e quante. |
| `test_guardie.py` | Le guardie di sicurezza, provate su cartelle vere. |
| `test_guasti.py` | Un guasto detto in italiano, e nessuno che sparisce in silenzio. |
| `test_harness.py` | Le due idee prese in prestito da deepseek-harness, provate sul serio. |
| `test_harness_modifica.py` | Scrivere dentro un documento e' l'azione che non si annulla da se'. |
| `test_harness_prova.py` | Il verificatore: si applica solo se i test non peggiorano. |
| `test_harness_studio.py` | Nova Harness, profilo «studio»: aprire, trovare, leggere intorno. |
| `test_kb_qualita.py` | I difetti che non perdevano dati ma degradavano la memoria col tempo. |
| `test_kb_review2.py` | I nove rilievi della seconda review incrociata. |
| `test_kb_store.py` | I quattro difetti che facevano perdere dati veri, gia' scritti su disco. |
| `test_leggere_non_scrive.py` | Leggere non scrive. |
| `test_mcp_strumenti.py` | Il server MCP di NOVA: dichiara quello che sa fare, e sa fare quello che dichiara. |
| `test_memoria_seconda_strada.py` | COM-15. La domanda non e' «hai chiamato kb_note?», e' «te lo sei ricordato?». |
| `test_percorsi_ostili.py` | Spazi, accenti, apostrofi, parentesi, e percorsi lunghissimi. |
| `test_pianificazione.py` | Automazioni che partono da sole, e il fascicolo da cui si pescano i fatti. |
| `test_prefisso.py` | Il prefisso del prompt non deve cambiare fra un turno e l'altro. |
| `test_procedure.py` | Le procedure imparate: riconoscimento, registrazione, aggancio all'agente. |
| `test_registro.py` | Il registro delle azioni che non si annullano. |
| `test_registro_ricerca.py` | Un registro che non si cerca e' un registro che si legge il primo giorno. |
| `test_ricette_ngram.py` | I trigrammi, la pesca larga, e la fusione dei doppioni. |
| `test_ripiego_app.py` | Aprire un'applicazione una volta sola, anche quando l'avvio tarda. |
| `test_ripiego_sistema.py` | Un guasto a meta' resta un guasto: non si rifa' per altra strada (D322). |
| `test_riservatezza.py` | Cosa NON deve finire nel vault. |
| `test_riservatezza_buchi.py` | I segreti che il guardiano del vault lasciava passare. |
| `test_routing.py` | Verifica i cinque difetti corretti, senza toccare modelli veri. |
| `test_scrittura.py` | Una scrittura interrotta non deve lasciare un file a meta'. |
| `test_segreti.py` | La porta del vault non lascia entrare le credenziali. |
| `test_taglio.py` | Tagliare la conversazione di rado, non a ogni turno. |
| `test_visione.py` | COM-11. Il modello locale che non vede, e cosa succede se lo si ignora. |
| `test_voce.py` | Voce: le decisioni che si prendono senza rete. |

## `prove/gemelli/`: 32 prove

Cosa serve: un banco Rust costruito con `cargo`: la prova stampa la riga per costruirlo.

| prova | cosa controlla |
|---|---|
| `test_browser_rust.py` | Il JavaScript che parte verso la pagina dev'essere lo stesso. |
| `test_cartelle_rust.py` | Riconoscere una cartella sincronizzata deve dare lo stesso esito in Rust. |
| `test_catalogo_rust.py` | Il verdetto sul modello deve essere identico in Rust e in Python. |
| `test_cervelli_rust.py` | Cosa NOVA dice a un cervello che vive fuori, e che dev'essere lo stesso. |
| `test_cli_locali_rust.py` | `nova config`, `nova configura`, `nova modelli`, `nova cli-predefinite`: le stesse risposte del Python che l'installatore chiamava (D350). |
| `test_componenti_cli_rust.py` | `nova componenti`: lo stesso elenco del Python, e gli scaricamenti veri da uno specchio in casa (D351). |
| `test_componenti_rust.py` | Il catalogo dei componenti deve dire la stessa cosa in Rust. |
| `test_configurazione_rust.py` | Leggere la configurazione deve dare lo stesso risultato in Rust. |
| `test_contesto_rust.py` | La finestra di conversazione in Rust deve tagliare esattamente come in Python. |
| `test_dati_rust.py` | «Dove sono i miei dati?» deve rispondere identico in Rust. |
| `test_documenti_rust.py` | `read_document` in Rust contro `read_document` in Python. |
| `test_docx_rust.py` | Per modificare un .docx non serve una libreria di .docx — e va dimostrato. |
| `test_fogli_rust.py` | I fogli di calcolo devono ragionare uguale in Rust. |
| `test_giudizio_rust.py` | Le due meta' leggono gli stessi logit e danno lo stesso giudizio. |
| `test_clm_rust.py` | Le teste di CLM in Rust danno le stesse probabilita' di quelle del banco, su teste e vettori qualunque e nel formato che legge il demone. |
| `test_clm_scelte_dot.py` | Le scelte dei Dot per CLM (D404), senza modelli: le domande del banco vengono da `banco-testi-clm`, cioe' dal demone; dal registro entrano solo le scelte che non ha fatto CLM, e un voto sotto 6 insegna il gradino sopra; una situazione simile al banco resta fuori; le soglie misurate finiscono in `teste.json`, il Rust le legge e ne rifiuta una fuori da 0-1. |
| `test_giudizio_solo_testo.py` | La domanda del giudice ai cervelli di fuori e' quella del modello di casa, carattere per carattere; le risposte si leggono. |
| `test_guasti_rust.py` | I guasti in Rust devono dire le stesse parole, e coprire le stesse chiavi. Il guardiano delle credenziali, in Rust e in Python: cosa va rifiutato e cosa va ricordato, dal D408 anche un valore fra parentesi o virgolette (rifiutato), una parola fra parentesi o caporali dopo «token» e un numero dopo «token» (ricordati); dal D409 una parola con l'elisione, una parola lunga minuscola, una domanda, il grassetto e i nomi di codice (ricordati), e parole attaccate con le maiuscole o un nome con una cifra (rifiutati). |
| `test_harness_rust.py` | L'harness deve tagliare e cercare uguale in Rust. |
| `test_imparare_rust.py` | Da uno scambio, il demone deve imparare le stesse cose di `memory.py`. |
| `test_mcp_rust.py` | Il protocollo MCP in Rust deve rispondere la stessa busta del Python. |
| `test_memoria_rust.py` | BM25 e fusione: le due versioni devono dire la stessa cosa. |
| `test_modelli_rust.py` | La ricerca dei modelli in Rust deve trovare quello che trova Python. |
| `test_nodi_rust.py` | Il nodo della memoria deve avere la stessa forma su disco in Rust. |
| `test_pianificazione_rust.py` | «Ogni lunedi' alle 9» deve dare lo stesso istante in Rust e in Python. |
| `test_registro_novad.py` | `novad --registro`: lo stesso racconto di `python -m nova --registro` (D357). |
| `test_registro_rust.py` | Il registro in Rust deve dire esattamente quello che dice in Python. |
| `test_ricette_rust.py` | Le due versioni delle ricette devono dire la stessa cosa. |
| `test_salita_rust.py` | Salire di gradino e girare a vuoto devono decidersi identici in Rust. |
| `test_scala_rust.py` | La scala in Rust deve decidere esattamente come decide in Python; anche la scala consigliata, nelle otto combinazioni di cosa c'e' (D379). |
| `test_semina_rust.py` | La prima mappatura del PC scrive in Rust gli stessi nodi del Python. |
| `test_strumenti_rust.py` | Gli strumenti dichiarati allo stesso modo, in Rust. |

## `prove/demone/`: 58 prove

Cosa serve: il binario `novad` costruito. Su Windows la cartella dei binari di
prova va fra le esclusioni di Defender (`Add-MpPreference -ExclusionPath`, da
amministratore): il 26 novembre, con le firme di quel giorno, Defender ha
messo in quarantena a meta' suite il `novad.exe` appena costruito, lanciato
dalle prove, come «Behavior:Win32/Execution.A!ml», e le prove dopo sono
uscite con «WinError 225».

| prova | cosa controlla |
|---|---|
| `test_approvazione.py` | Il ponte delle approvazioni: chi chiede aspetta, chi risponde sblocca. |
| `test_demone_albero.py` | Fermato un Dot, cade tutto l'albero della sua CLI (D415), con una CLI finta che fa partire un nipote: il compito risulta fermato, e il nipote non c'e' piu'. |
| `test_demone_apm.py` | L'APM e i progetti dei Dot (D402), con due cervelli finti, «piccolo» e «grande» (a consumo): coi Dot spenti non c'e'; Claude vede i cinque strumenti dei progetti; un nome che non e' un nome di cartella, una richiesta vuota, una cartella che non c'e' e un progetto doppio sono un no; l'APM chiede il piano all'Architetto (il compito e' suo), lo fa guardare al legale col cervello grande, chiede ad AR chi fa il ruolo che manca, e scrive a Nova piano, squadra, tetto e domande, senza affidare niente prima del via; col via affida fase dopo fase, chi viene dopo riceve la consegna di prima, il capo giudica ogni consegna, la revisione guarda le due fasi, il legale guarda all'inizio, dopo ogni fase e prima del rilascio, e a Nova arriva il resoconto; la spesa conta i cervelli a consumo; una fase bocciata la rivede l'Architetto e si rifa'; dal D438 i dubbi del legale dopo una fase vanno all'Architetto col perche' del legale e diventano compiti della fase dopo, mentre quelli prima del rilascio lo fermano e col via riparte; un secondo progetto aspetta in coda; fermato prima del via si ripropone; il tetto toccato lo ferma. Nova tramite (D403): a fine progetto l'evento con la frase, detta solo con la voce accesa; un cambio in corso aspetta il compito in mano a un Dot (finto, trattenuto) senza affidarne altri, poi l'Architetto rivede il piano dalla fase 2, il compito fatto e uguale non si rifa', e riparte da solo; a Nova solo la proposta, il cambio e la fine; un cambio che passa il tetto lo ferma, e col tetto nuovo riparte; un cambio prima del via fa rivedere il piano, lo riguarda il legale e si ripropone; un cambio senza cosa, a un progetto che non c'e' o finito e' un no. Dal D404 ogni controllo dell'APM (il legale, la revisione, il resoconto) e' anche nel registro delle decisioni, col cervello e l'esito. Dal D407 la cartella di ogni progetto: le cartelle fisse, un compito con la sua cartella nel suo reparto (con l'esperimento solo per chi misura, e il reparto col nome del ruolo per un assunto), compito.md e consegna.md, il Dot che sa dove lavorare e come consegnare, le sezioni della consegna in idea, errori e test e nell'indice, il ToDo spuntato, l'analisi delle fasi, il paper della scrittura prima del legale del rilascio, il resoconto, il progetto di prima del D407 spostato coi piani, e una cartella per progetto. Dal D410 il cambio in corso dice a Nova anche le domande del piano nuovo. Dal D415, fermato il progetto, i suoi compiti ancora in coda escono dalla coda e col via si rifanno. Dal D416 ogni compito dice la squadra e la chat del progetto, un gruppo fatto dall'APM. Dal D422 un compito pronto per un reparto occupato va a un suo aiuto, trovato da AR con il perche', che entra nella squadra come «dati (aiuto 1)». Dal D424 i compiti segnati «(scheda video)» vanno uno alla volta: con la prima misura trattenuta parte il compito senza la scheda ma non la seconda misura, che parte quando la prima chiude; chi ha la misura sa che la scheda e' sua. Dal D426 `dot.progetti` dice che la scheda e' di una misura finche' e' aperta, e poi che e' libera. Dal D431, una fase bocciata e un piano rivisto che segna 1.1 «(fatto)»: 1.1 si fa una volta sola e 1.2 si rifa', `piano_pronto` lo tiene in `tenuti`, e il prompt dell'Architetto spiega il segno. Dal D440 un progetto esperimento arriva al via senza il legale dell'inizio, l'Architetto lo sa, il legale guarda solo prima del rilascio, e `dot.cambia_progetto` con `esperimento` e senza `cosa` lo accende e lo spegne senza un cambio del piano. |
| `test_demone_app.py` | Applicazioni, finestre e processi, dal demone. Fuori da Windows chiude per nome una copia di bash col nome `novabersaglio`, che aspetta una riga che non arriva: una copia di `sleep`, dove e' il programma unico di uutils (Ubuntu 26), col nome nuovo esce subito. |
| `test_demone_ar.py` | AR, le risorse dei Dot (D397, D398), con due cervelli finti, «piccolo» e «grande»: coi Dot spenti AR non c'e'; un modello vede `dot_assumi` e non `dot_crea`; AR chiede al cervello piu' grande, una volta, con cosa serve, il compito, i Dot che prendono compiti (non la direzione ne' il custode) e i cervelli; assume un Dot segnato come assunto, e il compito va tutto al cervello scelto; riprende chi c'e', e gli cambia il capo se serve; il ricercatore usa il cervello di AR per il piano e per ogni passo (scelto da AR) anche se il piano ne chiede un altro, e il revisore grande guarda lo stesso; la scelta e l'esito sono in `decisioni.jsonl` e nel diario di AR; una risposta senza JSON, un Dot che non c'e', il nome di un posto fisso o un capo che non prende compiti sono un no, e non nasce nessuno; all'accensione AR licenzia l'assunto fermo da piu' di trenta giorni (la cartella va in archivio col vault, esce dal gruppo, lo dice a Nova), e lascia chi ha fatto nascere l'utente, un capo coi suoi e chi e' nato da poco; l'utente licenzia chi vuole, ma non un posto fisso, il custode o un capo coi suoi. |
| `test_demone_architetto.py` | L'Architetto dei Dot e il piano di sviluppo (D400), con due cervelli finti, «piccolo» e «grande», e in cima una CLI finta che lascia un segno se la si chiama: coi Dot spenti non c'e'; Claude vede `dot_pianifica`; un nome di progetto che non e' un nome di cartella, una richiesta vuota, una cartella che non c'e' e una fase senza piano sono un no, e a mano non gli si affida niente; il piano lo fa il cervello grande, mai la CLI, con solo gli otto strumenti per leggere: legge il file del progetto, e scrivere un file o mandare un messaggio si rifiuta; un piano che non si legge torna indietro con tutti gli errori; la versione 1 va su disco in forma pulita, col progetto chiesto e la cartella, e l'esito per la chat dice quanto e' grande, le domande e il file; la revisione dell'utente porta il piano di adesso e la cartella di prima, e senza «Cosa cambia» torna indietro; una fase si rivede da sola due volte, alla terza decide l'utente, e dopo una sua revisione il conto riparte; tre piani illeggibili fanno fallire il compito; il «ferma» lo ferma; con sole CLI nella scala (ne' un cervello con un indirizzo ne' Claude, D405) non pianifica; quando gli strumenti falliscono non sale alla CLI. Ogni piano ha la sua riga in `decisioni.jsonl`, e i piani non li giudica nessuno (D401). |
| `test_demone_automazioni.py` | Le automazioni del demone contro quelle del Python (D346). Dal D434 le ore del calendario coincidono anche quando la prossima cade dopo un cambio dell'ora legale: il 24 ottobre, sul PC Windows, il demone metteva «ogni mattina» delle 8 alle 7. Fuori da Windows lo si vede col fuso di chi ha l'ora legale (`TZ=Europe/Rome`). |
| `test_demone_azienda.py` | L'azienda dei Dot (D395, D396), con due demoni e nessun cervello: coi Dot spenti non nasce niente; accesi, senza riavviare, nascono la direzione (APM, AR, Architetto) e i reparti, fissi, con l'APM capo di tutti; la direzione e il legale non prendono compiti, non leggono la posta e non stanno nei gruppi, e la vista dice perche'; i reparti si'; un posto non si rifa' a mano, ne' col nome ne' col mestiere; un Dot dell'utente che si chiama come un posto resta suo e il posto resta vuoto, e se e' l'APM non nasce nessuno; a ogni accensione non si rifanno. |
| `test_demone_cervelli.py` | Passare la palla a un cervello piu' capace, dal demone; il giudice di casa e la sua riga nel registro delle decisioni; la delega coi Dot (D403): coi Dot spenti o senza Claude nella scala e' un no, va al primo Claude col collegamento MCP e lo sportello di Nova e la riga davanti al compito, e dopo si delega come prima, senza strumenti. |
| `test_demone_claude.py` | Cio' che Claude Code vede del demone: gli strumenti e lo sportello. |
| `test_demone_cli.py` | Il demone fa un turno con un cervello che e' un **programma**, non un URL. |
| `test_demone_clm.py` | Senza le lettere decide CLM: sopra la soglia la delega sale, sotto si astiene, spento valgono le parole; e il registro dice chi ha deciso. |
| `test_demone_clm_a_richiesta.py` | CLM si accende quando serve e si spegne quando non serve (D426), con un server dei vettori finto che il demone accende davvero (`python -m clmfinto`, con `server.binary` puntato al Python della prova): all'avvio del demone CLM resta spento; la prima domanda lo accende, e intanto CLM si astiene; acceso, decide lui, e non se ne accende un altro; senza domande per `clm.spegni_dopo_s` il demone lo spegne. |
| `test_demone_clm_dot.py` | CLM nelle scelte dei Dot (D404), con vettori e teste finti: il custode decide con CLM nei due versi sopra la soglia, e sotto decide il cervello grande; AR riprende un Dot col cervello scelto da CLM senza chiedere al cervello grande, e quando CLM decide di assumere il Dot nuovo lo scrive il cervello grande, sapendolo; il registro dice chi ha deciso ogni parte, con le probabilita', il compito e la situazione; teste di prima del D404 non fanno queste scelte, e i vettori non si chiedono. |
| `test_demone_compiti.py` | Un compito pianificato fa il suo turno senza Python (D345). |
| `test_demone_consiglio.py` | `novad --consiglio`: la scala consigliata per quello che c'e' (il modello sul PC, Claude Code, Antigravity), con i nomi veri dal catalogo, e il file della configurazione che resta com'era, senza copie accanto (D379, D390). |
| `test_demone_conversazioni.py` | I Dot si parlano davvero e aspettano la scheda video libera (D421, D423), con un progetto fermo, due Dot e un cervello finto che risponde secondo il turno: un collega che sta lavorando riceve la domanda fra un turno e l'altro e risponde lui con `RISPONDO A`, mentre chi ha chiesto aspetta, e la risposta e' nella conversazione fra i due dopo la domanda; se intanto chiede qualcosa a chi lo aspetta non si aspettano a vicenda, risponde NOVA e lo dice; un collega che non risponde entro 8 secondi (`dots.secondi_per_rispondere`) lascia la risposta a NOVA, che lo dice; un Dot che scrive `ASPETTO LA SCHEDA VIDEO: giocofinto` aspetta finche' il programma finto (una copia di `sleep`, o di `ping.exe` su Windows) e' acceso, con un controllo al secondo, e riprende quando si chiude. Dal D425, con due «giochi» con lo stesso nome, il Dot che nomina il PID del primo riprende quando quello si chiude, col secondo ancora acceso, e il messaggio dice quale; col solo nome riprende dopo `dots.secondi_per_riguardare_la_scheda`, sapendo che puo' essere un altro programma e come dare il PID. Il «gioco» fuori da Windows e' una copia di bash che aspetta una riga che non arriva, non una copia di `sleep`: dove `sleep` e' il programma unico di uutils (Ubuntu 26), col nome nuovo esce subito. Dal D427 una domanda all'utente arriva a Nova con chi chiede, il compito e come rispondere; il Dot aspetta, la risposta scritta al Dot torna al compito e non anche nella posta; se l'utente non risponde in `dots.secondi_per_l_utente` il Dot va avanti e lo sa, e una risposta tardiva va nella posta; dal D439 il Dot va avanti con l'ipotesi piu' ambiziosa, e la risposta tardiva va anche al progetto come cambio, una volta, con chi aveva chiesto, il compito, la domanda e la risposta. Dal D429, mentre il Dot aspetta l'utente la scheda e la vista dicono `aspetta_te`; un compito affidato intanto e' la risposta e non va in coda; la stessa domanda, rifatta scritta un po' diversa, torna con la risposta di prima e all'utente arriva una volta sola. Dal D432 una consegna che cita la domanda gia' fatta, la chat e la scheda video, in una citazione e fra apici, e' la consegna intera: la domanda arriva all'utente una volta sola, nessuno aspetta la scheda e niente va in chat; e la domanda di prima rifatta con una riga in piu' sotto torna con la risposta di prima. |
| `test_demone_coperti.py` | Una consegna si giudica anche con un pezzo che sembra un segreto (D417), con un capo a 127.0.0.2, che per NOVA non e' in casa: il voto arriva, al capo arriva tutto tranne il pezzo, coperto, con la nota; il pezzo resta in `coperti.jsonl` e il diario dice quanti; una frase segreta fatta di parole non parte; un pezzo che Gio dice non segreto da li' arriva in chiaro, e la decisione ha la sua copia buona. |
| `test_demone_custode.py` | Il custode dei permessi (D384), con due cervelli finti e un Claude Code finto: un Dot chiede a lui quando Nova chiederebbe all'utente; decide il modello di casa (si', no, «non so»), se no il cervello grande (CONSENTI, NEGA, una risposta illeggibile che e' un no); con l'autonomia piena non si chiede; Nova chiede ancora all'utente; il Claude di un Dot, attraverso il ponte vero col gettone del Dot, passa dal custode per gli strumenti di NOVA e per lo sportello, e un gettone falso non viene servito. |
| `test_demone_documenti.py` | Leggere un documento, dal demone. |
| `test_demone_domande.py` | I Dot chiedono invece di supporre (D419), con un progetto fermo, due Dot e un cervello finto: un turno con `CHIEDO A` non e' la consegna, la domanda va al legale e a un collega, e le risposte tornano al Dot nello stesso compito; il legale ha la richiesta del progetto e il compito, il collega il suo ruolo e le sue consegne; le domande restano nel diario del progetto, nella chat del progetto con i messaggi `ALLA CHAT` e nel diario del Dot; il capo invece del voto fa una domanda, il Dot risponde nella sua conversazione e il capo vota con la risposta; tre volte per il Dot e due per il capo, poi si consegna e si vota; fuori dai progetti le righe restano nella consegna. Dal D420 una domanda su piu' righe arriva intera, e un messaggio arrivato nella chat mentre il Dot lavora gli arriva al turno dopo; il capo vede le domande del Dot con le risposte. Dal D421 il collega libero risponde lui, nella sua conversazione e col suo diario; nella chat del progetto restano solo i messaggi `ALLA CHAT`, e la domanda con la risposta sta nella conversazione fra chi chiede e chi risponde, anche col legale. |
| `test_demone_dot.py` | I Dot nel demone (D382), con un cervello finto: un Dot nasce con nome e ruolo, riceve compiti senza far aspettare, li fa uno alla volta senza chiedere il permesso all'utente (un file scritto con «conferma sempre» nel pannello, deciso dal custode), tiene la conversazione su disco, si ferma senza fermare il resto, e dopo un riavvio riprende il compito a meta'. Il capo giudica la consegna, e il diario lo dice (D401). |
| `test_demone_dot_accesi.py` | I Dot si accendono solo dove conviene (D389), con la memoria video fissata dalla prova (`NOVA_PROVA_VRAM_MIB`, 8 GB): di serie, senza abbonamenti ne' API, sono spenti, il pannello dice perche', un Dot non nasce e non riceve compiti, a Claude e al modello di casa non arriva nessuno dei loro strumenti (58); accesi a mano nascono, lavorano, e gli strumenti tornano (62, con `dot_assumi` al posto di `dot_crea`, che dal D397 e' della persona); spenti, un Dot finisce il compito in corso e non prende il successivo, che fa appena riacceso; un'API nella scala li accende, con «solo sul PC» no; Claude Code nel catalogo li accende, e a mano si spengono lo stesso. |
| `test_demone_dot_fra_loro.py` | I Dot parlano fra loro (D388), con un cervello finto che riconosce chi gli parla: la piramide (il capo e i suoi sottoposti, i capi che non si possono dare, i nomi presi); i gruppi che fa Nova; la posta che arriva subito e si legge al compito dopo, insieme alla squadra; il capo che affida ai suoi e non agli altri, va in attesa, fa un altro compito, e riprende con gli esiti di tutti; a Nova si consegnano solo i compiti che ha dato lei; un Dot che scrive a Nova finisce in chat, e in un gruppo scrivono solo i membri; chiedere un Dot ad AR e fermarlo resta di Nova (D397), e un Dot senza sottoposti non fa gruppi (D392); un capo che a ogni ripresa riaffida si ferma dopo cinque attese. |
| `test_demone_dot_harness.py` | Quello che la vista dei Dot nell'harness legge dal demone (D391, D392), con un cervello finto: `dot.vista` e' solo della persona; un Dot che legge un file e ne scrive un altro (con `~` nel percorso) li lascia nella scheda e nella vista di tutti, col percorso sciolto, il compito e lo strumento, e un evento per l'harness; la chat del Dot ha i passi del compito, i messaggi che manda e quelli che riceve, e chi scrive dall'harness firma come Nova; l'organigramma col capo e come sta ogni Dot, i gruppi coi messaggi, la chat di un gruppo; come Teams: un messaggio a piu' Dot insieme (non a Nova ne' al custode), un Dot che scrive a un altro, un capo che fa un gruppo coi suoi e non con gli altri, e non cambia quelli di Nova; la lista delle conversazioni con la chat fra di loro e i messaggi nuovi da contare, i gruppi interni dentro quello che li contiene. |
| `test_demone_elevato.py` | Un comando confinato non riceve mai i poteri dell'amministratore, nemmeno da un demone elevato: o parte senza (gruppo non attivo, cartella degli Amministratori non scrivibile, `write_roots` si') o il demone rifiuta e lo dice (D369). Va lanciata da amministratore; da utente normale, e in CI, esce 2: la guardia in CI e' la prova Rust `windows_un_comando_non_riceve_i_poteri_dell_amministratore`. |
| `test_demone_fascicolo.py` | Il fascicolo, il registro dichiarato e «dove sono i miei dati», nel demone (D352). |
| `test_demone_file.py` | Gli strumenti sui file, dentro il demone, con il modo di tornare indietro. |
| `test_demone_giudici.py` | I giudici senza mani (D405), con un Claude finto che dice con che strumenti e' partito e una CLI finta che si ricorda cosa riceve: con una CLI e Claude nella scala un progetto va dall'inizio alla fine, e l'Architetto, il legale, AR, il capo, la revisione e il resoconto chiedono a Claude senza strumenti (la riga di comando esatta, il modello del gradino, un passo, dalla cartella vuota `giudice/`), mentre l'Architetto ha `Read`, `Glob` e `Grep` e parte dalla cartella del progetto, e la CLI lavora ma non giudica mai; nel registro chi ha deciso e' il gradino; un Claude che dice di avere Bash fa scartare la risposta, e AR e l'Architetto dicono perche'; senza cartella l'Architetto non ha strumenti; il custode, per il Claude Code di un Dot, chiede a Claude senza mani (col ponte `nova` costruito); con un cervello a indirizzo giudica lui; con sole CLI non giudica nessuno, e lo si dice. Dal D411 un piano non fatto per un giudice che mancava, rimesso il giudice, col via si richiede una volta e il progetto arriva al via. Dal D437 un controllo oltre il tempo (il legale, con Claude a 3 secondi) si riprova una volta col tempo di un compito dei Dot, e la cronologia lo segna `riprova`; se non risponde nemmeno la seconda volta, il progetto si ferma e dice che era la seconda. |
| `test_demone_harness.py` | Le proposte di NOVA nell'harness, dal demone (D339). |
| `test_demone_harness_strumenti.py` | Gli strumenti `harness_*` del demone contro quelli del Python (D344). |
| `test_demone_impara.py` | A turno finito il demone impara i fatti durevoli, come `memory.py`. |
| `test_demone_in_pausa_all_avvio.py` | Un progetto in corso, quando NOVA si riaccende, va in pausa e Nova chiede (D444), con un progetto scritto a mano gia' col via e una CLI finta che lavora a lungo: alla prima accensione il progetto va in pausa e Nova chiede anche senza compiti aperti; col via l'APM affida il compito; spento il demone a meta' e riacceso, il progetto e' fermo col perche' della riaccensione, il compito che era in corso e' fermato, la CLI non riparte, Nova chiede «Riprendo con i Dot?» col compito da rifare, e col via il compito si riaffida. Serve il demone costruito (`cargo build --release -p novad`). |
| `test_demone_intoccabili.py` | I file che solo NOVA scrive e i compiti oltre il tempo (D410), con un Dot su una CLI finta che scrive su disco da sola, come Antigravity: all'accensione `config.json` e i Dot hanno la loro copia buona; un Dot che riscrive `config.json` lo ritrova com'era byte per byte, la sua versione e' da parte, il compito risulta non andato col perche' in testa all'esito, il diario lo dice e il custode lo scrive a Nova; un `dot.json` scritto da un Dot sparisce dall'elenco e resta da parte; un compito oltre il tempo si riprova una volta, con la nota di riprendere dal disco, e la prima volta ha avuto `dots.secondi_per_compito` e non il secondo della chat; un cambio dell'utente a Dot fermi resta suo e diventa la copia buona; un Dot licenziato non torna; una riga scritta da un Dot in `decisioni.jsonl` se ne va, quelle di NOVA restano e la versione del Dot e' da parte (D412). |
| `test_demone_live.py` | Gemini Live nel demone (D386), con un server websocket finto scritto sul protocollo: le 30 voci per il pannello, con la scelta e da dove viene la chiave senza dirla; «Ascolta» manda la voce chiesta e il modello, mette la chiave nell'indirizzo e non nei messaggi, e torna cosa ha detto e quanto ha parlato; una voce che non c'e' diventa Kore; con `solo_locale` o senza chiave non si collega a niente; un modello non vede e non chiama le due capacita'; la chiave non finisce nei log, nemmeno a livello debug. |
| `test_demone_memoria.py` | Il demone scrive nella memoria, e quello che scrive lo rilegge NOVA. |
| `test_demone_modello_locale.py` | Il demone accende il modello di casa quando un turno ne ha bisogno (D358). |
| `test_demone_motore_guasto.py` | Un compito dei Dot col motore guasto sale al gradino sopra (D441), con una CLI finta sul primo gradino e un Claude Code finto sul secondo, un Dot per prova: la CLI che si chiude senza scrivere niente fa salire subito il compito, che consegna con Claude, e il diario ha `sale_dopo_il_guasto` da dove a dove e perche', senza `riprova`; la CLI che va oltre il tempo si riprova una volta (D410), poi il compito sale, e Claude ha la nota di riprendere dal disco; un compito che va bene sulla CLI resta sulla CLI. Dal D442 una consegna della CLI bocciata dal capo, che Claude non riesce a rifare nemmeno alla riprova, resta fatta con la nota della bocciatura, e il diario ha voto, rifatto, riprova e `rifatto_non_andato`. Serve il demone costruito (`cargo build --release -p novad`). |
| `test_demone_nova_e_i_dot.py` | Nova chiama i Dot (D387), con un cervello finto: un Dot si chiede ad AR solo col si' dell'utente, e AR lo assume (D397); Nova affida con «conferma sempre» senza chiedere; quando il Dot finisce, `dot.consegna` porta la riga per la chat con l'esito e la frase da dire, che va a voce solo con la voce accesa; un compito dell'utente non si consegna a Nova; `dot.stato` elenca, dice i compiti, e legge l'esito e il rapporto; un Dot che prova ad affidare a chi non e' suo sottoposto si sente dire di no (D388); Claude vede i quattro strumenti, con `dot_assumi` e senza `dot_crea`. |
| `test_demone_pagella.py` | La pagella dei Dot (D401), con tre cervelli finti, «piccolo», «medio» e «grande»: AR assume un Dot e il cervello scelto resta nella sua scheda; il capo (l'APM, se non ne ha uno; il suo capo, se ce l'ha) giudica ogni consegna col cervello grande, e il voto va nella pagella e nel registro; un compito affidato direttamente parte dal cervello del Dot; una consegna bocciata si rifa' col gradino sopra, che riceve il voto e il perche', e arriva il lavoro rifatto; due bocciate fanno salire il Dot, cinque consegne da 8 in su lo fanno scendere, col perche' nel registro; gia' in cima e bocciato ancora, AR lo dice a Nova; un voto che non si legge non giudica. |
| `test_demone_permessi.py` | Prima di agire si chiede: il turno del demone e la porta MCP. |
| `test_demone_prova_del_compito.py` | Un compito di codice ha la sua prova, e non e' fatto se non passa (D445), con un progetto scritto a mano che aspetta il via, quattro compiti con `(prova: ...)` per quattro reparti, una CLI finta sul primo gradino e un Claude Code finto sul secondo, che fa anche il giudice: il compito riceve la riga `PROVA DEL COMPITO:` e la regola, e con `PROVA: passata` e' fatto in un turno; con `PROVA: fallita` si rifa' sulla CLI con la nota e il perche', e alla seconda passa senza Claude; senza la riga (citata in una citazione e fra apici non vale) si rifa' sulla CLI e poi sale a Claude; se non passa nemmeno li' il compito risulta fallito, con il perche' in testa all'esito; il diario ha `prova_non_passata` con la volta e i gradini. Serve il demone costruito (`cargo build --release -p novad`). |
| `test_demone_portale.py` | Il portale: un altro dispositivo parla col NOVA del PC solo se abbinato (D448), con un cliente TLS scritto in Python al posto del dispositivo: spento di serie, fuori chi non saluta o non e' abbinato, l'abbinamento col codice e il rientro col gettone, il portale che non e' fra le capacita', la riaccensione col demone, il dispositivo dimenticato che esce subito, lo spegnimento, e la porta che si riapre spegnendo e riaccendendo di fila; e il microfono di un dispositivo (D455): al primo pezzo nasce il suo orecchio, un pezzo illeggibile non rompe il canale, dalla pipe del PC il metodo non c'e', e quando il dispositivo esce l'orecchio si chiude; e la sua bocca (D457): lo stato dice se ascolta, quanto sente e se parla, e la prova dell'altoparlante gli manda un secondo di nota a 24 kHz, che non arriva a chi guarda e basta. Ascolta solo su `127.0.0.1`. |
| `test_demone_quota.py` | La quota finita di una CLI si aspetta (D414), con due Dot su una CLI finta che la prima volta risponde come Antigravity («Individual quota reached… Resets in 1s»): i compiti non risultano falliti e si fanno, la CLI riparte dopo il tempo detto piu' il margine, il diario lo dice e a Nova lo si dice una volta sola. Dal D430 un Claude Code finto risponde come il 17 ottobre («You've hit your session limit · resets <ora>», col minuto dopo quello fra 60 secondi): il compito aspetta fino a quell'ora piu' il margine, si fa, e il diario e Nova lo dicono. |
| `test_demone_recinto.py` | Il confine vale anche **dopo** che il comando e' partito. Su Windows anche l'elenco delle voci, la cartella di lavoro e `--togli` (D367). |
| `test_demone_recinto_strumenti.py` | Gli strumenti installati nel profilo partono nel recinto solo con `tool_roots`. Dove la cartella e' degli amministratori la prova lo dice e esce 2 (D367). |
| `test_demone_registro.py` | Quello che fa il demone finisce nello stesso registro di quello che fa NOVA. |
| `test_demone_rete.py` | Il web senza browser, le cartelle note e le procedure, dal demone. |
| `test_demone_ricerca.py` | La ricerca del demone, col browser senza finestra, con un browser vero. |
| `test_demone_ricercatore.py` | Il ricercatore (D383), con due cervelli finti e un Claude Code finto: il piano lo fa il cervello grande, ogni passo il cervello del piano; il revisore fa rifare un gradino piu' su il passo scarso, e anche quello di un cervello che non risponde; il rapporto in `rapporti/` con le fonti controllate (vista, non vista, da verificare se ha letto Claude); ogni scelta del cervello in `decisioni.jsonl`; il vault del Dot che non tocca quello di Nova; un piano che non si legge tutto al cervello grande. Dal D416, in un compito di un progetto, le pagine lette salvate nella cartella del compito e il rapporto li', con le fonti salvate contate a parte. Dal D419 un passo chiede al legale, riprende con la risposta, e la domanda resta nel diario del progetto. Dal D429 la risposta dell'utente a un passo arriva anche al passo dopo. Dal D430 un revisore che ha finito la quota fa aspettare il compito, che si rifa' e rivede il passo, e nessuna revisione passa per illeggibile. Dal D435, dopo due salite dallo stesso cervello, i passi dopo partono gia' dal grande, e il diario e le scelte lo dicono. Dal D436 un compito interrotto a meta' (il demone si spegne durante il passo 2 e si riaccende) riparte dal passo 2, senza rifare il piano ne' il passo 1, e alla fine la ripresa su disco non c'e' piu'. |
| `test_demone_riparazione.py` | NOVA si ripara in Rust: banco, prove, binari nuovi, e ritorno (D349). |
| `test_demone_schermo.py` | Lo schermo in un'immagine, dal demone. |
| `test_demone_semina.py` | La prima mappatura del PC, fatta dal demone quando si accende (D365). |
| `test_demone_sistema.py` | Gli appunti, il volume, le notifiche, l'ora e com'e' fatto il PC, dal demone. |
| `test_demone_tetto_dei_turni.py` | Un compito dei Dot che Claude Code ferma sul tetto dei turni riprende (D433), con un Claude Code finto che si ferma quando la domanda lo chiede e, come quello vero, dice la sua sessione anche fermandosi: il compito riprende una volta, nella stessa sessione (`--resume`), con la nota di riprendere da dove era, e consegna; il diario ha la riga `riprova` col tetto dei turni; un compito che si ferma sul tetto anche la seconda volta riprende una volta sola e risulta non andato. Serve il demone costruito (`cargo build --release -p novad`). |
| `test_demone_turno.py` | Il demone fa un turno intero da solo: chiede, esegue, risponde; e lascia la decisione, senza segreti. La conversazione si dimentica anche col nome vuoto, come la dimentica il guscio (D386). A un cervello in HTTP se ne offrono 58, coi Dot spenti a mano: i quattro dei Dot arrivano solo coi Dot accesi (D387, D388, D389). |
| `test_demone_uno_solo.py` | Un demone solo (D413): due demoni accesi insieme sullo stesso indirizzo, con un Dot che ha un compito in coda; ne resta uno, l'altro se ne va subito con codice 3 e dice perche', quello rimasto risponde, il compito si fa una volta sola, e un terzo acceso dopo se ne va anche lui. |
| `test_demone_web.py` | Il browser di NOVA, guidato dal demone, con un browser vero. |

## `prove/macchina/`: 16 prove

Cosa serve: una macchina vera: Windows, uno schermo, l'audio, Chrome.

| prova | cosa controlla |
|---|---|
| `test_app_finestre.py` | Avviare, portare davanti e chiudere: senza modelli di ricerca. |
| `test_app_installate.py` | L'elenco delle applicazioni, chiesto al registro invece che a PowerShell. |
| `test_appunti.py` | Gli appunti chiamati direttamente, senza shell in mezzo. |
| `test_browser_blocco.py` | Le due mani nuove sul browser: incollare un blocco e consegnare un file. |
| `test_cestino.py` | Cancellare in un modo che si puo' disfare, anche se il nome ha un apostrofo. |
| `test_finestre.py` | Le finestre aperte, chieste a Windows invece che a PowerShell. |
| `test_modello_flag.py` | Come si accende il modello: i flag che cambiano il doppio dei numeri. |
| `test_notifiche.py` | Una notifica non deve costare nove secondi di NOVA. |
| `test_pianifica.py` | NOVA si da' appuntamento con se stessa, e l'istruzione arriva intera. |
| `test_powershell.py` | Un posto solo da cui si chiama PowerShell, e una codifica sola. |
| `test_promemoria.py` | Un promemoria che parte davvero, e senza righe di comando annidate. |
| `test_schede.py` | La memoria video si legge anche se la scheda non e' NVIDIA. |
| `test_scrittura_senza_tastiera.py` | Scrivere dentro un campo **senza toccare la tastiera e senza il fuoco**. |
| `test_sistema.py` | Com'e' fatto il PC, chiesto al sistema invece che a una query. |
| `test_tastiera.py` | Premere i tasti sapendo dove finiscono. |
| `test_volume.py` | Il volume chiesto a chi lo tiene, invece che premuto a colpi di tasto. |
