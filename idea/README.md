# idea/

Ogni possibile miglioria, anche solo teorica o non ancora decisa. Per ognuna: cosa, perché, cosa costerebbe. Un'idea non è un impegno: quando si decide di farla passa in [`piano/`](../piano/README.md), quando la si scarta resta qui con il perché.

Aggiornato all'11 ottobre 2026. Le idee che c'erano già erano sparse nei documenti: qui sono raccolte, con il rimando a dove sono nate.

## CANT-12: decisioni tipizzate al posto delle euristiche

**Cosa.** NOVA decide molte cose con liste di parole, soglie ed espressioni regolari: quale cervello serve, se una frase è un fatto da ricordare, se un ricordo è pertinente, se una chiamata è rischiosa. Un modello «System One» risponde a domande tipizzate (scelta, punteggio, sì/no) con una probabilità, senza generare testo. Il censimento delle decisioni e il confine su cosa può uscire dal PC sono già scritti in `nova-decisioni`. La metà pura, dai logit al giudizio, è già in `nova-giudizio`. Manca la metà che parla a un modello.

**Le strade raccolte** (in [`docs/verso_la_beta.md`](../docs/verso_la_beta.md), sezione CANT-12):

- **I logit delle lettere**, come Rizzo Flow: una domanda a scelta multipla e le probabilità delle lettere dopo un solo passaggio del modello, con il llama-server che NOVA già accende. Le probabilità si leggono con `n_probs`, e il prefisso comune si riusa con `cache_prompt`: tutti e due vanno verificati prima.
- **CLM-v0.1-8B** (aggiunto da Gio il 28 settembre): un Qwen3-8B congelato più due teste da circa 20M parametri, Apache 2.0. Sul suo banco rende quanto Jev o meglio. Misurato il 4 ottobre con `misure/banco_clm.py`: il vettore lo dà llama-server (`--embeddings --pooling last`), anche lo stesso che fa la chat, e Q8_0 sposta poco i giudizi rispetto al bf16 (4 su 52), Q4_K_M troppo (11 su 52). Ma sulle domande del banco delle lettere, senza addestrarlo, ne indovina 2 su 10 in italiano e 4 in inglese con le opzioni corte, 5 e 6 con le risposte intere. Così com'è non è un giudice per NOVA.
- **jevlike**: un classificatore addestrato su un codificatore piccolo. Vuole dati per addestrarlo.

**Perché.** Un conto sbaglia dove i conti sbagliano: una soglia di lunghezza impara le frasi lunghe e inutili e butta «mi chiamo Gio».

**Cosa costerebbe.** Per CLM le tre misure sono fatte (sopra, e i numeri in `verso_la_beta.md`). Resta una strada sola: **addestrare le teste sulle decisioni di NOVA**. Il repository di CLM lo prevede (`train/finetune.py --task choice`) e le teste sono piccole, ma servono esempi etichettati delle decisioni del censimento, in italiano, e un banco tenuto da parte su cui misurarle; e il vettore resta legato al Qwen3-8B, quindi vale solo per chi usa quel modello o accetta un secondo modello acceso (6.149 MiB di VRAM a Q4_K_M, 9.362 a Q8_0). Poi, come per le lettere, un banco che confronti i giudizi con le euristiche di oggi. Quel banco c'è per `QualeCervello` (D372): CLM senza addestramento fa 12 su 34, le parole 20, le lettere da 30 a 34. Dove CLM potrebbe avere un vantaggio pratico, ancora da misurare: **molti candidati** (i 58 strumenti del modello di casa, i pezzi di memoria per `QuantoCentra`), dove le lettere si fermano a ventisei e CLM tiene i vettori dei candidati già calcolati; **molte domande sullo stesso stato**, dove un vettore solo serve a tutte; e **imparare dalle lettere**: il modello grande etichetta, con le lettere, migliaia di compiti, e le teste di CLM si addestrano su quelle etichette, su Colab come proponeva Gio. Il primo dei tre l'ho misurato (6 ottobre, `misure/banco_strumento_clm.py`): fra i 58 strumenti CLM mette primo quello giusto 8 volte su 40 nel formato migliore, BM25 19. Resta l'addestramento, e per gli strumenti i dati ci sarebbero gia': ogni volta che il modello grande sceglie uno strumento per una richiesta, quella coppia e' un esempio etichettato. Dal 6 ottobre NOVA conserva la richiesta accanto agli strumenti usati (D374, `decisioni.jsonl`). **Addestrato lo stesso giorno** (D375, `misure/clm_addestra.py`) su dati sintetici etichettati dal modello grande: `QualeCervello` da 27 a 29 su 34, lo strumento giusto primo fra 58 da 27 a 32 volte su 40. **Entrato il 7 ottobre** (D378) dove le lettere non ci sono: chi usa come motore rapido un cervello di fuori. Prima delle lettere avrebbe peggiorato (sul PC di sviluppo le lettere di Gemma fanno 33 su 34). La soglia c'e': 0,8, scelta su 482 compiti nuovi, 95,5% d'accordo col maestro su quelli che decide. Restano aperte: CLM per scegliere gli strumenti da offrire al modello di casa (senza buttare la cache, e misurando quanto spesso lascia fuori quello giusto); un Qwen3-8B Q4_K_M al posto del Q8_0, che occupa 6.149 MiB invece di 9.347 e fa un vettore in 48 ms invece di 63, ma con teste addestrate sui vettori del Q8_0 va riaddestrato o almeno rimisurato; il giudice per chi ha gia' Qwen3-8B come cervello di casa, dove il server dei vettori e' lo stesso.

## La scala consigliata per altri fornitori

Nata col D379 (7 ottobre). **Cosa.** Oggi il consiglio conosce tre cose: il
modello sul PC, Claude Code e Antigravity. Restano fuori Codex (un
abbonamento a OpenAI), le API con una chiave (OpenRouter, Groq, Together) e
Gemini CLI con una licenza enterprise. **Perche'.** «Si usa quel che si ha»
vale anche per chi ha solo quelli. **Cosa costerebbe.** Per Codex sapere se
ha fatto l'accesso e con quali modelli, e una ricetta decisa con Gio; per le
API, una chiave c'e' gia' in configurazione, ma quale modello sia «rapido» e
quale «difficile» dipende dal fornitore. E prima una verifica che manca
anche per Antigravity: cosa stampa `agy models` su un PC dove l'accesso non
e' stato fatto. Oggi un elenco non vuoto vale come accesso fatto, ed e'
verificato solo sul PC di sviluppo, dove l'accesso c'e'.

## I motori spuntati anche fuori dalla scala

Nata col D390 (9 ottobre). **Cosa.** Un motore spuntato e non usato da
nessuna voce oggi resta solo spuntato. Potrebbe essere l'elenco da cui
`cervelli.delega` e `cervelli.secondo_parere` prendono a chi chiedere, e da
cui un Dot sceglie il suo cervello. **Perche'.** La spunta direbbe «questo lo
posso usare», e la scala «questo lo uso da solo»: due cose diverse, oggi
scritte una sola volta. **Cosa costerebbe.** Leggere `brains.routing.motori`
in quei tre posti, decidere cosa fare quando la lista manca (le scale scritte
prima del D390 non ce l'hanno), e una prova per ognuno.

## I file di un comando, e la scheda di un Dot con la domanda

Nate col D391 (9 ottobre). **Cosa.** Due cose che la vista dei Dot
nell'harness non fa. La prima: i file toccati da un comando di shell; oggi
si vedono solo quelli degli strumenti di NOVA. La seconda: guardando un Dot,
chiedere a Nova «cosa sta facendo?» senza nominarlo, come oggi la domanda
porta con se' il file aperto. **Perche'.** Un Dot che programma lavora molto
coi comandi; e la scheda aperta e' il contesto piu' ovvio. **Cosa
costerebbe.** Per la prima, guardare la cartella prima e dopo il comando
(nel recinto si sa dove puo' scrivere), senza indovinare dal testo del
comando; per la seconda, una postilla «sta guardando il Dot X» accanto a
quella dei file (`nova_harness::aperti`), e una prova che la porti.

## Una voce che parla davvero: un modello speech-to-speech davanti a NOVA

Aggiunta da Gio il 7 ottobre: i tempi morti, il microfono e le interruzioni vengono dalla catena voce -> testo -> cervello -> voce, che occupa memoria e somma ritardi. Serve un modello che ascolti e parli da solo, e che passi il lavoro a NOVA. Per dopo, ed e' un di piu': chi ha una chiave la usa, guidato da NOVA, gli altri restano con la voce di oggi.

**Cosa.** Un modello vocale davanti, NOVA dietro: lui tiene la conversazione, e quando serve agire chiama una funzione di NOVA (`delega`, `quale cervello`); decide CLM o, per chi non lo vuole, le lettere del modello o le parole; le cose complesse salgono al gradino successivo, e lui intanto continua a parlare e poi racconta il risultato. E' lo strato «per parlare» dell'idea qui sotto.

**Provato il 7 ottobre**, con una chiave della Gemini API senza credito, dal contenitore di lavoro (negli Stati Uniti, non dall'Italia), con script fuori dal repository e una domanda a voce sintetica (non un microfono):

- `gemini-3.8-live` risponde in italiano, breve e naturale; la domanda a voce l'ha trascritta giusta;
- primo pezzo di voce: da 0,63 a 1,08 s dopo una domanda scritta; da 1,45 a 1,93 s dalla fine di una domanda a voce, compreso il tempo per capire che si e' finito di parlare; una volta su quattro 25,36 s, senza errore, e non so perche';
- la funzione finta `delega`, non bloccante: chiamata da sola dopo 2,69 s riscrivendo il compito per intero, «Ci sto lavorando proprio ora» detto mentre aspettava, il risultato (mandato dopo 4 s) riassunto a voce senza chiederlo;
- token: 282 di voce in uscita per 11 s di audio, circa 26 al secondo;
- sul piano gratuito, dalla console di Gio: richieste al minuto e al giorno illimitate, 65.000 token al minuto (il picco della prova: 575); il tetto vero e' il contesto della sessione, 131.072 token in entrata, che in una conversazione lunga si riempie perche' ogni turno ricarica la conversazione. Il TTS separato (`gemini-3.8-flash-tts`) ha 10 richieste al giorno gratis: con Live non serve.

**Le altre strade guardate** (7 ottobre). In locale: PersonaPlex di NVIDIA (Moshi rifinito, full-duplex, voce e persona dai prompt, licenza commerciale), Moshi di Kyutai e Mini-Omni2 parlano solo inglese e non usano strumenti; un adattatore italiano di Moshi esiste, ma il suo autore lo dice inutilizzabile; Qwen3-Omni parla italiano e chiama funzioni, ma e' un 30B da circa 79 GB in bf16. Nel cloud: GPT-Live-1 di OpenAI (full-duplex, delega a un modello dietro, 5 cent al minuto piu' il modello), la Realtime API (gpt-realtime-mini, da 6 a 15 cent al minuto misurati da altri), ElevenLabs Agents (8 cent al minuto piu' l'LLM; non e' chiaro se sia speech-to-speech).

**Cosa costerebbe.** Un cervello nuovo che parla in WebSocket e in audio, col microfono e l'altoparlante del guscio, e le funzioni di NOVA dichiarate al modello vocale. La voce esce dal PC: e' un cervello di fuori, scelto apposta, mai di serie. Sul piano gratuito, nello Spazio economico europeo i dati non addestrano i modelli di Google (termini della Gemini API, in vigore dal 23 marzo 2026), ma per offrire la Gemini API a utenti europei di un'app i termini chiedono i servizi a pagamento: se NOVA la proponesse a chi la installa, va letto bene. Chi ha un abbonamento Google AI Pro o Ultra ha anche 10 o 100 $ al mese di crediti per la Gemini API (dal 27 gennaio 2026); che valgano per la Live API non e' scritto.

**Fatta l'8 ottobre** (D386, nel piano), con Gemini Live: dopo «Nova», scelta nel pannello. Restano aperte: riprendere dopo una pausa la stessa conversazione di Live con la maniglia, invece di aprirne una nuova (NOVA ricorda gia', il modello vocale no; va verificato quanto vale una maniglia, e se e' scaduta si apre come oggi); il «ferma» riconosciuto sul PC anche durante Live, che oggi passa dal modello; parlarle sopra anche con le casse, togliendo l'eco della voce dal microfono; una seconda voce dal vivo (la Realtime API, GPT-Live-1) dietro le stesse funzioni.

## OpenDots: colleghi sempre accesi, fra testo, chiamate e Slack

Aggiunta da Gio il 5 ottobre, come spinta per NOVA insieme all'harness, e da decidere insieme alle strade di CANT-12 in un'integrazione sola.

**Deciso il 7 ottobre** (nel piano): i Dot si fanno dentro NOVA, in Rust, e da OpenDots si prende solo il disegno. Niente Node ne' Docker; vivono nell'harness, Nova li puo' chiamare, e il primo e' un Dot solo, sempre acceso. Quello che segue resta come lettura di OpenDots.

**Cosa.** [OpenDots](https://github.com/CopilotKit/OpenDots) di CopilotKit, licenza MIT, in alpha: «Always-on AI coworkers that move between text, calls, and Slack». È un modello da cui partire, non un servizio: lo si installa e lo si configura. Ogni agente, un «Dot», ha la sua chat, può parlare in chiamata e rispondere nei thread di Slack, e può avere un computer suo (profilo del browser, file, shell) dentro un contenitore di OpenBot. Le chiamate affiancano alla voce in tempo reale un secondo agente che lavora, così la conversazione va avanti mentre gira il lavoro lungo. Prima di uno strumento una scheda chiede «Approve & save» o «Decline». È in TypeScript, Node.js 24, con React e AG-UI per portare messaggi, chiamate agli strumenti e stato fra il server e l'interfaccia. Il modello è un endpoint compatibile OpenAI (`OPENAI_BASE_URL`), la voce usa la Realtime API di OpenAI, le conversazioni stanno in CopilotKit Intelligence (con `INTELLIGENCE_API_KEY`; la documentazione nomina anche un Intelligence ospitato in proprio), le pagine in un SQLite locale. Di Windows la documentazione non parla. Letto dal README e da `docs/SETUP.md` il 5 ottobre, non provato.

**Perché.** È quello che a NOVA manca fuori dal PC: esserci in Slack e in una chiamata, e lavorare mentre si parla. Le parti si accostano a cose che NOVA ha già. La scheda di approvazione è il ponte delle approvazioni (`caps_approvazione`). Il computer di un Dot è un posto separato dove l'agente lavora, come il recinto. E il demone sa già fare un turno in una conversazione sua, fuori dalla chat (i compiti, D345). L'endpoint compatibile OpenAI potrebbe essere il llama-server di casa, e gli strumenti di NOVA arriverebbero ai Dot dal ponte MCP che c'è già (`nova mcp`), harness compreso: i documenti e i progetti di un Dot diventerebbero quelli dell'harness.

**Cosa costerebbe.** Prima le domande, poi il codice:

- **Cosa esce dal PC.** Con la configurazione del README escono le conversazioni (Intelligence) e la voce (OpenAI), e in `compose.yml` la telemetria di CopilotKit è accesa se non la si spegne (`COPILOTKIT_TELEMETRY_DISABLED`, predefinito `false`). Con `solo_locale` acceso non si può; e anche spento, in una conversazione intera possono esserci proprio le credenziali che il D236 tiene in casa per sempre. A meno di un Intelligence ospitato in proprio e di una voce di casa (`nova-voce`: Kokoro e whisper.cpp). Da verificare se OpenDots accetta un adattatore vocale diverso.
- **Le dipendenze.** Node.js 24, e Docker per i contenitori (`compose.yml`, `deployment/computers`). NOVA ha appena smesso di volere Python per installarsi (D350); un runtime in più va pesato.
- **Due confini.** Il computer di un Dot è un contenitore di OpenBot, il recinto di NOVA su Windows è un AppContainer (D367). Quale vale, quando un Dot usa gli strumenti di NOVA?
- **Su Windows** va provato da zero.

La strada più corta per misurarlo: OpenDots acceso così com'è, con il modello di casa al posto di OpenAI e `nova mcp` come fornitore di strumenti, su un compito vero dell'harness.

## NOVA a strati: uno per parlare, uno per lavorare, e i Dot organizzati come un'azienda

Aggiunta da Gio il 5 ottobre: «si sta sviluppando un ecosistema notevole». Tiene insieme le due voci qui sopra, CANT-12 e OpenDots.

**Cosa.** Tre strati. (1) Un modello piccolo per la conversazione, che risponde subito e chiama quello grande solo quando serve. (2) Un giudice veloce, CLM o le lettere, per le decisioni facili e prima di tutto per quella che le regola tutte: questa richiesta la gestisco io o la passo al cervello grande? (3) Il cervello grande lavora per conto dei Dot, che si organizzano in una struttura «industriale», con un capo, chi guida un gruppo, chi tiene il progetto, chi esegue. Anche le prove e il collaudo (UAT) passano dal giudice veloce. Sotto, quello che NOVA ha già: la memoria (`nova-memoria` e il vault), i permessi e il recinto, l'harness per documenti e progetti.

**Perché.** La forma c'è già in piccolo. `nova-scala` dice che «il modello locale orchestra» e passa la palla a un gradino più alto quando il compito lo supera. La prima decisione del censimento di CANT-12 è proprio `QualeCervello`, che oggi si prende con liste di parole. Un giudice veloce al posto di quelle liste è il primo passo, e serve a tutto il resto. Per le prove c'è un appiglio misurato da altri: dopo un addestramento leggero, CLM è il verificatore migliore pubblicato su due banchi di agenti che scrivono codice, cioè sceglie la soluzione buona fra più candidate (Terminal-Bench 2.1 87,6%, DeepSWE 81,6%, dal README di CLM). Scegliere fra più tentativi è quello che fa un collaudo.

**Cosa costerebbe.** Le misure di oggi frenano due promesse:

- **I millisecondi.** Con CLM sono millisecondi solo le teste, e i candidati già calcolati. Ogni testo nuovo, cioè ogni frase dell'utente, costa un passaggio di Qwen3-8B: 59–92 ms sul PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X), e da 6.149 a 9.362 MiB di VRAM (sopra, in CANT-12). Le lettere costano un passaggio del cervello che è già acceso.
- **Il giudice va addestrato.** Senza addestrarlo, sulle nostre domande CLM sceglie quasi a caso (2 su 10 in italiano). Per instradare o per collaudare servono esempi etichettati. Dal 6 ottobre NOVA registra le sue decisioni (D374), e con dati sintetici etichettati dal modello grande CLM fa da 27 a 29 su 34 a `QualeCervello` (D375).
- **La cascata, misurata** (6 ottobre, `misure/banco_cervelli_fuori.py`). CLM decide quando la sua prima scelta arriva a 0,8, sotto chiama il cervello grande: `QualeCervello` 32 su 34 con 8 chiamate, lo strumento 36 su 40 con 8, dove il grande da solo fa 34 e 40 con tutte le chiamate. La soglia e' stata guardata sugli stessi casi: va scelta su casi nuovi.
- **Due modelli accesi.** Il piccolo per parlare e il grande per lavorare devono stare insieme nella memoria del PC, o il grande va acceso a richiesta, come oggi accende il modello di casa quando serve (D358), pagando l'attesa.
- **Un'azienda di agenti.** Ogni livello in più moltiplica le chiamate al cervello grande, e con loro il costo e i posti dove un errore si propaga. Ogni Dot che agisce passa dai permessi e dal recinto come NOVA, non da regole sue; e un giudizio può solo stringere una guardia, mai allentarla (D313). **Decisa l'8 ottobre** (D385, nel piano): l'APM in cima, AR che assume, un tetto di spesa per progetto che l'utente conferma col via.

L'ordine che ne viene: registrare le decisioni e le correzioni; un giudice per `QualeCervello`, misurato contro le liste di oggi; poi il modello piccolo per parlare; per ultimi i Dot organizzati, quando i primi tre reggono.

## Osservare tutto il sistema, e le istantanee del disco

**Cosa.** Sentire cosa succede sul PC mentre succede (ETW su Windows, eBPF su Linux, EndpointSecurity su macOS). E fotografare il disco prima di un'azione per poter tornare indietro del tutto (VSS, APFS, overlayfs).

**Perché.** Oggi il ritorno indietro è il giornale più il cestino: copre i file che NOVA tocca con i suoi strumenti, non quello che fa un comando qualunque. Un'istantanea coprirebbe tutto.

**Cosa costerebbe.** Da stimare: di codice non ce n'è. Il vecchio README le dava come fatte, e D359 le ha tolte per questo.

## Un prompt su misura per il modello di casa

**Cosa.** Le regole del prompt nominano 26 strumenti che al modello di casa non si offrono: `web_*`, `ui_*` tranne `ui_windows`, `harness_*`, `fascicolo_*`, `avvisi_recenti`, `azione_registra`, `registro_racconta`. Il modello li può chiamare lo stesso per nome, ma senza schema indovina gli argomenti. Si potrebbe comporre il prompt dal pezzo offerto: per il modello di casa solo le regole degli strumenti che ha.

**Perché.** Il Python aveva la stessa incoerenza. Un'istruzione che nomina uno strumento senza schema porta a chiamate con argomenti sbagliati, e ogni tentativo costa un giro.

**Cosa costerebbe.** Aggiungere quegli strumenti al pezzo fisso non si può: prompt e schemi passerebbero da circa 44.800 a circa 61.800 caratteri, cioè circa 15.500 token al rapporto misurato di 0,25 token a carattere. Su 16.384 non resterebbe quasi niente per la conversazione (D361). Servirebbe dividere le regole per strumento, in `nova-contesto`, e una prova che il prompt di ogni cervello nomini solo strumenti che quel cervello riceve.

## Il modello di casa acceso all'avvio

**Cosa.** Accendere llama-server quando parte il demone, invece che alla prima domanda.

**Perché.** La prima risposta non aspetterebbe il caricamento.

**Scartata per ora** (D358): costa gigabyte di memoria video anche a chi quel giorno usa Claude, e la versione Python non l'ha mai fatto. Si può riaprire come impostazione, spenta di serie.

## Riseminare i progetti nuovi

**Cosa.** La prima mappatura del PC si fa una volta sola (D365). Un progetto nato dopo entra in memoria solo se NOVA lo impara parlando, o se si rilancia `novad --semina`. Si potrebbe riguardare le cartelle dei progetti ogni tanto, per esempio una volta alla settimana, e aggiungere solo quelli nuovi.

**Perché.** La mappa invecchia: dopo qualche mese i progetti su cui si lavora non sono più quelli del primo giorno.

**Cosa costerebbe.** Poco codice: `trova_progetti` c'è già. Da decidere cosa fare di un progetto sparito dal disco (archiviarlo o lasciarlo) e come non riscrivere un nodo che l'utente ha corretto a mano: `salva` fonde, ma la fusione di un corpo corretto con quello scansionato va provata.

## Le persone nella prima mappatura — scartata

**Cosa.** Il Python deduceva i collaboratori dai commit dei repository e ne scriveva un nodo per ciascuno, con l'email.

**Perché è scartata.** Scelto con Gio (D365): nel vault finivano nomi ed email di persone che a NOVA non hanno mai detto niente, e ci restavano per sempre. Una persona entra in memoria quando è l'utente a nominarla.

**Cosa costerebbe riprenderla.** Un consenso esplicito, e una prova che nessuna email entri nel vault senza.

## Il recinto nel kernel, a ring 0

**Cosa.** Detto da Gio il 30 settembre, per dopo: arrivera' il momento di lavorare a ring 0, con l'assembly dove serve, e senza compromessi nemmeno con Linux. Il recinto di oggi usa quello che il sistema offre a un programma normale: Landlock su Linux (D301), e su Windows il token ristretto e il job object che sono il primo punto del piano. A ring 0 il confine lo terrebbe codice di NOVA dentro il kernel: un minifilter del file system su Windows; su Linux un programma eBPF agganciato ai controlli di sicurezza del kernel (BPF LSM), o un kernel costruito apposta.

**Perche'.** Da un programma normale certe cose non si chiudono: un comando confinato puo' chiedere a un processo fuori dal recinto di agire al posto suo (il servizio delle attivita' pianificate, WMI, un server COM, D-Bus su Linux). Dal kernel si vede ogni apertura di file e ogni processo che nasce, anche quelli fatti nascere da altri su richiesta del comando: e' il punto da cui quella strada si puo' chiudere, anche se capire chi ha chiesto cosa non e' gratis.

**Cosa costerebbe.** Molto, e va detto intero prima di cominciare. Su Windows un driver del kernel si carica solo firmato: serve un certificato EV e la firma di Microsoft, e un errore non chiude un programma, ferma il PC. Su Linux un modulo esterno non puo' registrarsi fra i controlli di sicurezza del kernel: resta BPF LSM, che va acceso all'avvio del kernel (`lsm=...,bpf`) e che molte distribuzioni tengono spento, oppure un kernel proprio. Le prove girano in macchine virtuali, non sul PC di chi sviluppa. Va dopo il recinto da programma normale, che resta comunque: e' quello che serve a chi non installa un driver.

## Chiudere le cartelle di terzi aperte a tutti i pacchetti

**Cosa.** Le cartelle di terzi aperte a ALL APPLICATION PACKAGES (sul PC di sviluppo, con GPU RTX 4060 Ti, 16 GB di VRAM, 32 GB di RAM DDR5, scheda madre Gigabyte B650 EAGLE AX e CPU Ryzen 5 7600X: le tre di Segnalazione errori di Windows e `NVIDIA Corporation\Drs`) il contenitore le può scrivere, e oggi NOVA le rileva e le dichiara (D367). Un divieto intestato al contenitore non le chiude (provato, con nessuna maschera), e senza ALL APPLICATION PACKAGES PowerShell non parte.

**Perché.** Un confine che dichiara i suoi buchi è onesto, ma resta bucato. Una strada da provare: un token del contenitore con identità di controllo (restricting SID) solo sue, così che la scrittura richieda anche una voce intestata a un'identità che quelle cartelle non hanno.

**Cosa costerebbe.** Una ricerca vera: il token ristretto in scrittura della strada A ha già dato problemi con .NET, e metterlo dentro un contenitore è un territorio non provato. Va misurato prima su PowerShell, su `git` e su `python`.

## L'eseguibile del passo da amministratore in una cartella protetta

**Cosa.** Windows, nella richiesta di conferma, mostra il nome dell'eseguibile e non gli argomenti. `novad.exe` oggi sta in una cartella che l'utente può scrivere, e un altro programma potrebbe sostituirlo mentre si aspetta la conferma.

**Perché.** È il limite di ogni elevazione, e cade se l'installatore mette `novad.exe` in una cartella protetta (Program Files) o se il passo da amministratore è un eseguibile a parte, firmato.

**Cosa costerebbe.** Cambia l'installatore e l'aggiornamento, e per la firma serve un certificato.

## La rete spenta anche su Linux

**Cosa.** `shell_senza_rete` spegne la rete su Windows. Su Linux il racconto dice che la richiesta è ignorata: Landlock non tocca la rete.

**Perché.** Le versioni recenti di Landlock dovrebbero saper limitare le connessioni TCP: da verificare sulla documentazione del kernel prima di promettere qualcosa.

**Cosa costerebbe.** Poco in codice, ma la regola è per porte e non per «tutta la rete»: va deciso cosa lasciare (DNS, il demone stesso).

## Una temporanea per comando anche su Windows

**Cosa.** La cartella temporanea del contenitore la impone Windows, è una sola ed è condivisa fra i comandi in corso. Si svuota quando ne finisce l'ultimo. Su Linux ogni comando ha la sua.

**Perché.** Due comandi insieme possono vedersi i file temporanei.

**Cosa costerebbe.** Da capire se un contenitore per comando (un profilo per comando) è praticabile: ogni profilo ha una cartella e una voce nel registro.

## I residui delle prove nel `%TEMP%`

**Cosa.** Migliaia di voci `nova-*` in `%TEMP%` (8.492 il 2 ottobre sul PC di sviluppo, con GPU RTX 4060 Ti, 16 GB di VRAM, 32 GB di RAM DDR5, scheda madre Gigabyte B650 EAGLE AX e CPU Ryzen 5 7600X: `nova-r2`, `nova-kb`, `nova-q`, `nova-scelta`, `nova-priv`, `nova-segreti`...) sembrano residui delle prove del progetto. Non l'ho verificato.

**Perché.** Ingombrano, e rallentano chi scorre quella cartella. Non sono segreti, ma sono residui.

**Cosa costerebbe.** Trovare quali prove non ripuliscono e farle ripulire; una prova che fallisce se `%TEMP%` cresce dopo una suite.

## Il `SyntaxWarning` di `nova/runtime.py`

**Cosa.** Una prova che analizza i sorgenti Python (`prove/progetto/test_dove_stanno_i_dati.py`) emette `SyntaxWarning: invalid escape sequence` alla riga 191 di `nova/runtime.py`, un docstring che contiene `C:\v1.2.3\`. C'è anche sul commit di partenza.

**Perché.** Con Python più nuovi diventerà un errore.

**Cosa costerebbe.** Una riga: raddoppiare la barra o rendere il docstring grezzo.

## I comandi non confinati di un demone elevato

**Cosa.** Senza `write_roots` non c'e' recinto, e un comando di un demone elevato gira con i poteri del demone (D369). Si potrebbe togliere i poteri anche a quelli.

**Perché.** La prova `test_demone_elevato.py` e D369 promettono che un comando **confinato** non riceve mai i poteri dell'amministratore: i comandi non confinati restano fuori da quella promessa. E per chi vuole amministrare il PC con NOVA elevato, togliere i poteri a tutti toglie anche quella possibilità: è una scelta, non una svista.

**Cosa costerebbe.** Applicare il token ridotto e la console ereditata anche quando `permessi` è vuoto (poche righe, la parte difficile è già fatta), e decidere con Gio se NOVA elevato debba poter fare cose da amministratore.

## Una pseudoconsole al posto della console tutta sua del demone elevato

**Cosa.** Dare a ogni comando confinato di un demone elevato una pseudoconsole (`CreatePseudoConsole`) invece di far ereditare a tutti la console privata del demone.

**Perché.** Oggi il demone elevato lascia la console da cui è partito (i log su console e il Ctrl+C non gli arrivano più) e i comandi in corso insieme condividono la stessa console privata, che può quindi essere letta dall'uno o dall'altro.

**Cosa costerebbe.** Non è misurato se la pseudoconsole soffre dello stesso `0xC0000142` della console nuova con un token ridotto: va misurato prima. Poi è un cambio grande nel punto in cui si crea il processo.

## Il demone elevato senza nessuna console

**Cosa.** Provare in isolamento il caso di un demone elevato che non ha alcuna console (un servizio, un avvio staccato): oggi `console_privata` ne crea una, ma l'unico caso misurato è quello di una console condivisa.

**Perché.** La CI di Windows gira da amministratore e potrebbe non avere una console: nel dubbio la correzione la crea, ma non l'ho visto succedere.

**Cosa costerebbe.** Una prova in un processo avviato staccato (`DETACHED_PROCESS`) da elevato, che lancia un comando confinato e controlla che parta.

## Il titolo della finestra, tagliato, nelle anteprime di `type_text` e `press_keys`

**Cosa.** Nell'anteprima che chiede la conferma, tagliare il titolo della finestra in primo piano oltre una certa lunghezza, in Python (`nova/tools/system.py`) e in Rust (`nova-strumenti`, `capacita.rs`) allo stesso modo.

**Perché.** Il titolo lo decide un altro programma: il 4 ottobre una scheda di Edge ha portato l'anteprima di `press_keys` a 213 caratteri. Chi approva deve leggere la riga intera, e la parte che conta, cosa si sta per fare, finisce in mezzo a un titolo che non ha scelto nessuno.

**Cosa costerebbe.** Poche righe per lato e un confronto gemello sulla stessa regola di taglio. Da decidere con Gio: un titolo tagliato dice meno su **quale** finestra sia, che e' proprio l'informazione per cui c'e' (D143).

## Il motore delle automazioni dice quando fallisce

**Cosa.** `pianificazione.racconta` scrive «motore attivo» se l'attività «NOVA - pianificazione» esiste. Dovrebbe guardare anche com'è finita l'ultima volta (il `LastTaskResult` dell'Utilità di pianificazione), e dire «il motore non parte» quando esce con un errore.

**Perché.** Dal 2 al 5 ottobre l'attività è uscita con 2 a ogni giro, perché lanciava un `nova` di agosto, e chi chiedeva il calendario avrebbe letto «motore attivo». Il controllo prima di registrarla (D370) copre quel caso, non un binario che invecchia dopo.

**Cosa costerebbe.** Leggere l'esito senza dipendere dalla lingua: `schtasks /query /v` stampa intestazioni tradotte, quindi l'API dell'Utilità di pianificazione, o PowerShell. Più lo stesso in `nova/pianificazione.py`, che è il gemello.

## `bin/` vecchio, preferito a `core/target/` più nuovo

**Cosa.** `binario()` (in Rust) e `binari.trova` (in Python) prendono prima l'eseguibile in `bin/`, poi quello in `core/target/release/`. Sul PC di chi sviluppa `bin/` invecchia finché non si rilancia `build.ps1`: il 5 ottobre sul PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X) c'erano un `nova.exe` del 30 agosto e un `novad.exe` del 9 settembre. Si potrebbe avvisare quando il file in `bin/` è più vecchio di quello in `core/target/release/`.

**Perché.** Un eseguibile vecchio non dà errore finché non gli si chiede una cosa nuova, e a quel punto l'errore arriva lontano da dove si capisce.

**Cosa costerebbe.** Un confronto di date in due funzioni gemelle, e decidere con Gio cosa fare: avvisare soltanto, o preferire il più nuovo. Per chi installa `bin/` è l'unico, e non cambia niente.

## Vedere cosa leggono Claude Code e le CLI

**Cosa.** Lanciare Claude Code con `--output-format stream-json` invece di `json`, e raccogliere dalle sue chiamate agli strumenti (`WebFetch`, `WebSearch`, `Read`) gli indirizzi che ha letto, come fa `EsecutoreDemone::viste` con gli strumenti di NOVA. Per le CLI che lo permettono, lo stesso.

**Perché.** Il ricercatore controlla le fonti del rapporto contro quello che il Dot ha letto davvero (D383). Quando un passo lo fa Claude Code, NOVA non vede cosa ha letto, e le sue fonti restano «da verificare»: con Claude in cima alla scala possono esserlo quasi tutte, perche' fa il piano e i passi che il piano gli assegna.

**Cosa costerebbe.** Leggere un flusso di righe JSON invece di un oggetto solo in `lancia_claude`, e misurare che la risposta finale resti la stessa. Per Gemini CLI va guardato se esiste un'uscita equivalente. Va deciso insieme alla domanda aperta su un Dot che lavora su Claude Code (`docs/dots.md`).

## Il custode che chiede a Claude Code senza mani

**Fatta col D405** (11 ottobre), per tutti i giudici e non solo per il custode: `nova_core::giudice`. Resta qui com'era nata.

**Cosa.** Quando nella scala non c'e' nessun cervello che risponde a un indirizzo oltre al modello di casa — solo Claude Code o CLI — il custode dei Dot (D384) non ha a chi chiedere e nega. Potrebbe chiedere a Claude Code lanciato senza strumenti: nessun collegamento MCP, nessuno strumento permesso, una domanda sola.

**Perché.** Chi usa NOVA solo con Claude, e un'autonomia che chiede, oggi si vede negare dal custode tutto quello che Nova gli chiederebbe. Il custode non chiede a Claude Code perche' un giudice che legge testo scritto da altri non deve avere mani.

**Cosa costerebbe.** Va verificato quali opzioni di Claude Code tolgono davvero tutti gli strumenti in modalita' `-p` (una lista vuota di strumenti permessi, `--disallowedTools` per tutti), e provato con un Claude finto che i flag arrivino. Poi va deciso con Gio se basta.

## La consegna di un Dot dentro Gemini Live, e nella conversazione di Nova

Nata col D387, l'8 ottobre.

**Cosa.** Quando un Dot finisce un compito di Nova, oggi l'utente lo legge in chat e lo sente dalla voce di casa. Due cose restano fuori. Durante una conversazione con Gemini Live la consegna si scrive e non si dice: si potrebbe passarla a Live come testo, e Live la racconterebbe con la sua voce nel punto giusto della conversazione. E la consegna non entra nella conversazione di Nova: se l'utente poi chiede «com'e' andata?», Nova la rilegge con `dot.stato`.

**Perché.** Con Live acceso l'utente sta parlando proprio con NOVA, e scoprire solo dopo, in chat, che il lavoro era finito e' il contrario di un compagno che ti avvisa. E una Nova che sa gia' cosa le e' stato consegnato risponde senza un giro di strumenti.

**Cosa costerebbe.** Per Live: un canale dal demone alla sessione aperta (oggi `conversa` ascolta solo il microfono e il server), e un messaggio `clientContent` che non interrompa l'utente mentre parla; va provato come lo prende il modello. Per la conversazione di Nova: un messaggio senza una domanda davanti, o una domanda finta; va visto come lo prendono i cervelli della scala, e la cache del prefisso non cambia perche' si aggiunge in coda.

## I Dot dopo il D388: il capo che cambia, i gruppi col modello di casa, il capo fermato

Nate col D388, il 9 ottobre.

**Cosa.** Tre cose che i Dot fra loro non fanno ancora. Cambiare il capo di un Dot dopo la nascita, o spostarlo in un'altra parte della piramide. Fare i gruppi col modello di casa, che `dot.gruppo` non lo riceve. Fermare un capo e, con lui, i pezzi che ha affidato e che aspetta.

**Perché.** Senza la prima la piramide si sbaglia una volta e resta sbagliata; la faranno AR e l'APM, e ne avranno bisogno. Senza la seconda chi usa NOVA solo col modello del PC non ha gruppi, se non chiedendoli a Claude o alla porta del demone. Senza la terza un capo fermato lascia i sottoposti a lavorare per un compito che nessuno aspetta piu'.

**Cosa costerebbe.** La prima: un campo che cambia in `dot.json`, scritto tutto insieme, e una regola contro i giri (A capo di B capo di A). La seconda: circa cento token di schema in piu' per il modello di casa, che oggi ha 2.100 token per la conversazione contro una soglia di 2.000; si potrebbe accorciare un altro schema, o fare di `dot.gruppo` un modo di `dot.crea`. La terza: `dot.ferma` che chiude anche un compito in attesa e manda il «ferma» ai pezzi aperti, uno per uno.


## Gemini Live sente i rumori come parole

Nata il 9 ottobre, dalla prima conversazione vera con Gemini Live. **Cosa.**
Nella trascrizione sono comparse parole mai dette («chup», «que se», un «Sì»
isolato), e Gemini ci ha risposto. Con «interrompibile» acceso il microfono
va al server anche mentre NOVA parla, e il guadagno automatico
(`nova_live::guadagno`) alza il pezzo verso il picco obiettivo: alza anche il
fruscio. Due leve, da provare una alla volta: rendere meno sensibile il
riconoscimento del parlato del server (`realtimeInputConfig.
automaticActivityDetection`, con `startOfSpeechSensitivity` bassa e una
`prefixPaddingMs` piu' lunga; da verificare che il modello Live in uso la
accetti), oppure non alzare i pezzi sotto una soglia, come fa gia'
`normalizza` per whisper. **Perche'.** Una risposta a una parola mai detta
interrompe e confonde. **Cosa costerebbe.** Un campo nel `setup`, o una
soglia nel guadagno, e una prova a voce con le stesse cuffie: va misurato
quante parole finte spariscono e se le frasi dette piano arrivano ancora.

**Fatta il 19 novembre** (D446), quando e' successo di nuovo («¿Qué»,
«saber»): la sensibilita' del server e' bassa, la trascrizione ha la lingua,
e il guadagno viene dopo la pulizia del microfono, solo sulla voce.

## Un modulo di riduzione del rumore per il microfono

Chiesto il 9 ottobre. **Cosa.** Pulire il microfono prima che arrivi a
whisper e a Gemini Live. La strada piu' vicina e' RNNoise: in Rust c'e'
`nnnoiseless` (0.5.2, BSD-3, derivato da RNNoise di Xiph), che lavora a
48 kHz su pezzi di 480 campioni, cioe' 10 ms. Starebbe in `nova_voce`,
dove il microfono si apre (`audio::ascolta_con_attesa` e
`dal_vivo::microfono`), prima del ricampionamento a 16 kHz. **Perche'.** Il
rumore oggi fa due danni: Gemini Live risponde a parole mai dette, e whisper
davanti al quasi-silenzio inventa. **Cosa costerebbe.** Una dipendenza
senza modelli da scaricare (i pesi sono dentro il crate), il ricampionamento
a 48 kHz quando la scheda non lo e', e una misura prima di accenderla di
serie: le parole finte con e senza, il «Nova» riconosciuto con e senza, e
quanto tempo costa ogni pezzo. Da decidere: sempre accesa, o una scelta nel
pannello della voce.

**Fatta il 19 novembre per la voce dal vivo** (D446, `nova_voce::pulizia`):
accesa di serie, si spegne nel pannello; le misure sono nella riga del D446.
**Restano aperte:** lo stesso per la conversazione classica e per il
risveglio, dove c'e' whisper da rimisurare (le parole finte con e senza, il
«Nova» riconosciuto con e senza); DeepFilterNet al posto di RNNoise, se in
una stanza con altri rumori che cambiano (voci, televisione) non basta: toglie
di piu', ma porta un motore di reti e un modello piu' grosso; e nessuna delle
due toglie un'altra persona che parla vicino.

## Il guscio che accende due demoni insieme

Visto il 10 ottobre, nel registro del demone sul PC di sviluppo. **Cosa.** Alle
11:58 sono partiti due `novad` nello stesso istante: uno ha preso il canale,
l'altro e' uscito con «Accesso negato» (in `runtime\novad.err` ce ne sono
cinque cosi'). Nel mezzo tutti e due hanno fatto nascere i posti
dell'azienda, e uno dei due ha scritto «un posto dell'azienda non nasce:
commerciale». **Perche'.** Due pezzi del guscio chiamano
`demone::assicura_avviato` insieme, e ognuno vede il canale libero. Oggi
finisce bene per caso: il secondo esce. **Cosa costerebbe.** Un lucchetto
attorno all'accensione nel guscio (chi arriva secondo aspetta il primo), e
una prova che apre due richieste insieme a demone spento.

## Un cervello che NOVA non conosce, detto invece di diventare il modello di casa

Nata col D399. **Cosa.** Un gradino con un `brain` che non e' `locale`,
`api`, `claude` ne' una CLI conosciuta diventa il modello di casa, come nel
Python. Dirlo nel pannello e in `agente/pronto` («il gradino X usa Y, che
NOVA non conosce») invece di provare il modello di casa. **Perche'.** Il 10
ottobre il sintomo era «il modello locale non risponde» su una scala senza
modello locale. **Cosa costerebbe.** Un controllo in `mondo::scala_vera` o
in `agente::perche_non_pronto`, e decidere con Gio se un nome sconosciuto
deve ancora poter voler dire «locale».

## Un prompt su misura per l'Architetto

Nata col D400. **Cosa.** Il prompt di sistema dell'Architetto e' quello di
NOVA, con in coda chi e' e il formato del piano, come per ogni Dot. Quello
di NOVA spiega strumenti e regole che l'Architetto non usa: ne ha otto, e
legge e basta. Un prompt suo, corto, con il formato e i reparti.
**Perche'.** Gio ha chiesto il piano in Markdown per consumare meno token;
il prompt e' la parte piu' grossa di ogni domanda che resta. **Cosa
costerebbe.** Un ramo in `nova_dot::prompt` per l'Architetto, una misura dei
token prima e dopo (la prova di `strumenti_in_http` sa gia' contarli), e
decidere cosa del prompt di NOVA gli serve ancora (la lingua, l'ora).

## Le revisioni contate per fase, non per numero

Nata col D400. **Cosa.** Le revisioni automatiche si contano per il numero
della fase. Se una revisione rinumera le fasi (ne toglie una prima), il
conto della «fase 2» passa a un'altra fase. Dare a ogni fase un nome stabile
nel piano, o contare per nome. **Perche'.** Con l'APM le fasi gireranno
davvero, e una fase rinumerata potrebbe arrivare all'utente una volta prima
del dovuto, o una dopo. **Cosa costerebbe.** Una voce in piu' nel formato
(o il confronto dei nomi fra due versioni) e la prova che rinumera.

## I voti dei Dot nell'harness

Nata col D401. **Cosa.** Nella scheda di un Dot, accanto ai compiti, i voti
del capo col perche' e i cervelli che gli ha dato AR; nell'organigramma, il
cervello di ognuno. **Perche'.** Oggi la pagella sta su disco
(`pagella.jsonl`): chi vuole sapere come va un Dot deve aprirla a mano.
**Cosa costerebbe.** La pagella nella risposta di `dot.vista` per un Dot
(la vista ha gia' il suo cervello), e una sezione in `nova-shell/ui/dot.js`
con le sue traduzioni.

## Un Dot dell'utente col cervello fermo

Nata col D401. **Cosa.** Poter dire che un Dot nato a mano tiene il
cervello che gli ha dato l'utente: AR lo giudica lo stesso, ma non lo
sposta. **Perche'.** Oggi AR sposta tutti i Dot che prendono compiti, anche
quelli dell'utente, e l'utente puo' avere un motivo che la pagella non vede
(un abbonamento, la riservatezza). **Cosa costerebbe.** Un campo nel
`dot.json` e nel «+» dell'harness, e un ramo in `nova_core::pagella`.

## Il vault del progetto

Nata col D402 (deciso con Gio l'8 ottobre, non ancora fatto). **Cosa.** Una
memoria del progetto, condivisa dalla squadra: quel che un Dot impara sul
progetto lo trovano gli altri, accanto al proprio vault. **Perche'.** Oggi
le consegne passano solo nei testi dei compiti, da chi viene prima a chi
viene dopo; un Dot che entra a meta' non sa quel che si e' gia' trovato.
**Cosa costerebbe.** `progetti/<nome>/vault/`, la memoria di un Dot che
cerca in due vault (il suo e quello del progetto del compito), e decidere
chi ci scrive: tutti, o solo l'APM con le consegne approvate.

## Piu' progetti insieme

Nata col D402. **Cosa.** Lasciar girare piu' progetti, coi cervelli di
fuori. **Perche'.** Gio ha scelto uno alla volta per ora: il modello di casa
ha un posto solo, e la spesa si legge meglio. Con le API o gli abbonamenti
il limite e' il fornitore, non la scheda video. **Cosa costerebbe.** Il giro
dell'APM su tutti i progetti aperti invece che sul primo, e il tetto
gia' per progetto; da misurare quanti Dot lavorano insieme prima che un
fornitore dica «troppe richieste».

## Spazio per il modello di casa

Nata col D403. **Cosa.** Ridare contesto al modello di casa: alla
conversazione gli restano 2.011 token, 11 sopra la soglia di 2.000.
**Perche'.** Il prossimo strumento o la prossima riga per lui non ci sta
senza togliere qualcos'altro. **Cosa costerebbe.** Misurare quali
descrizioni degli strumenti che riceve si possono accorciare senza che
sbagli a usarli (le prove col modello vero), o alzare il contesto di serie
dove la scheda video lo regge.

## Il costo vero del resto, dopo un cambio

Nata col D403. **Cosa.** Stimare quel che resta di un progetto cambiato con
quel che sono costati davvero i compiti simili, invece di 0,30 $ a compito.
**Perche'.** La stima decide se l'APM riparte da solo o chiede il via: una
stima larga ferma per niente, una stretta fa sforare il tetto fino al 90%.
**Cosa costerebbe.** La spesa per compito c'e' gia' nel diario del progetto;
servono una media per ruolo e una prova che la confronti.

## La delega coi Dot provata con un Claude vero

Nata col D403. **Cosa.** Una prova, sul PC di sviluppo, in cui Claude Code
vero riceve la delega coi Dot e da' il progetto all'APM. **Perche'.** Le
prove usano un Claude finto: dicono cosa riceve (gli argomenti, il
collegamento, il compito), non se lo usa bene. **Cosa costerebbe.** Una
prova che spende, quindi fuori dalla CI, a mano, con un tetto piccolo.


## AR con le scelte vere

Nata col D404. **Cosa.** Riaddestrare CLM su chi lavora e sul cervello con le
righe vere di `scelta_ar`, coi voti dei compiti, quando ce ne saranno.
**Perche'.** Sui dati scritti apposta le teste arrivano al 77-85%
d'accordo su chi lavora e al 75-80% sul cervello: sotto il 95%, e CLM non
le fa. Le scelte vere sono il caso giusto, non un caso simile.
**Cosa costerebbe.** `clm_addestra.py veri` c'e' gia'; serve il progetto di
prova e qualche settimana di lavoro dei Dot, poi un giro di addestramento e
di soglie.

## Una soglia per verso, nel custode

Nata col D404. **Cosa.** Due soglie per il custode: una per consentire e una
per negare. **Perche'.** Con la soglia scelta (0,5) CLM consente 11 azioni
su 101 che il maestro nega; un si' sbagliato costa piu' di un no
sbagliato, e una soglia alta solo per il si' (a 0,99 nessun si' sbagliato)
terrebbe i no di CLM. **Cosa costerebbe.** Due chiavi in `soglie`, un ramo in
`nova_core::clm`, la misura per verso in `soglia_da`; e la decisione di Gio.

## Un secondo maestro per le scelte dei Dot

Nata col D404. **Cosa.** Far rietichettare le situazioni a Claude, come per
«quale cervello», e tenere solo quelle dove i due maestri vanno d'accordo.
**Perche'.** Le soglie misurano l'accordo con un maestro solo, Qwen3.8 27B:
dove sbaglia lui, CLM impara a sbagliare. **Cosa costerebbe.** Un comando
come `rietichetta` per il custode e per AR, e la spesa di Claude.

## Un modello per giudice

Nata col D405. **Cosa.** Un modello per ogni giudice che chiede a Claude
Code: per esempio Haiku o Sonnet per il voto del capo e per il custode, il
modello del gradino per l'Architetto. **Perche'.** Con Claude senza mani
ogni giudizio e' una domanda sull'abbonamento, e il voto del capo arriva a
ogni consegna: e' il giudice piu' frequente. Gio ha scelto il gradino com'e',
e il resto coi voti. **Cosa costerebbe.** Una chiave per giudice in
configurazione, e un confronto dei giudizi fra i due modelli sulle stesse
consegne prima di sceglierne uno.

## L'Architetto con Claude, con la sua memoria e coi file letti nel registro

Nata col D405. **Cosa.** Dare all'Architetto che lavora con Claude anche la
sua memoria (oggi legge solo i file del progetto), e scrivere nel registro
quali file ha letto, dalle chiamate a `Read` del flusso `stream-json`.
**Perche'.** Col cervello a indirizzo ha otto strumenti, memoria compresa, e
il registro dice quali ha usato; con Claude no. **Cosa costerebbe.** Per la
memoria, un server MCP di sola lettura legato al Dot, e una riga d'apertura
che lo ammetta (oggi qualunque server MCP fa scartare la risposta); per i
file, leggere gli eventi `tool_use` che `leggi_flusso` oggi salta.

## Antigravity come giudice

Nata col D405. **Cosa.** Far giudicare Antigravity quando `agy` avra' un
modo di partire senza strumenti. **Perche'.** Per chi ha solo l'abbonamento
Google. **Cosa costerebbe.** Ripetere la prova dell'11 ottobre (un file
chiesto, e guardare se lo scrive) a ogni versione di `agy`, e un modo di
sapere, come la riga d'apertura di Claude, con che strumenti e' partito.

## Il metodo controllato, non solo chiesto

Nata col D407. **Cosa.** Un piano in cui un compito di ricerca o di dati
non ha dopo di se' un compito di qualita' che lo ripete torna
all'Architetto, come un piano che non si legge; e una consegna di chi
misura senza `esperimento.md` compilato torna al Dot. **Perche'.** Oggi il
metodo sta nella domanda e nelle regole del compito: un modello che non lo
segue non viene fermato. **Cosa costerebbe.** Un controllo in
`nova_dot::piano::leggi` (con l'errore detto all'Architetto) e uno alla
chiusura del compito; e un caso per decidere cosa fare di un esperimento
che non si puo' rifare.

## Documenti dove lo dice Windows

Nata col D407. **Cosa.** Chiedere la cartella Documenti a Windows
(`SHGetKnownFolderPath`, `FOLDERID_Documents`) invece di cercarla per nome.
**Perche'.** Chi l'ha spostata in OneDrive o su un altro disco oggi avrebbe
i progetti in una `Documents` nuova accanto alla sua. **Cosa costerebbe.**
Una funzione in `nova-platform`, con il ripiego di oggi fuori da Windows.

## I Dot che restano nella cartella del compito

Nata col D407. **Cosa.** Controllare che un Dot scriva solo nella cartella
del suo compito e in `prodotto/` del suo progetto, con gli strumenti di
NOVA. **Perche'.** Oggi lo dicono le regole del compito, e basta.
**Cosa costerebbe.** Una guardia in `nova_core::permessi::per_un_dot` che
conosce il compito in corso; per Claude Code e le CLI, che hanno mani loro,
non basta.

## La vista «File» con quello che fanno Claude Code e le CLI

Nata con S0ex1, il 12 ottobre. **Cosa.** Mostrare nella vista «File»
dell'harness anche i file che un Dot tocca con le mani sue (Claude Code,
le CLI), e quelli che scrive l'APM nella cartella del progetto. **Perche'.**
Oggi la vista mostra solo gli strumenti di NOVA: un progetto fatto con
Claude, come S0ex1 sul PC di sviluppo, li' sembra fermo anche quando
lavora. **Cosa costerebbe.** Per Claude Code, le chiamate a `Write` e
`Edit` del flusso `stream-json` (come per «Vedere cosa leggono Claude Code
e le CLI»); per le CLI, guardare la cartella del compito prima e dopo; per
l'APM, un evento a ogni file che scrive.

## Le CLI dei Dot dentro un recinto

Nata col D410. **Cosa.** Lanciare la CLI di un Dot (Antigravity, Claude
Code) dentro il recinto di Windows (D367), con scrivibili solo la cartella
del progetto e quella del Dot. **Perche'.** Le copie buone rimettono a posto
i file di NOVA dopo; un recinto impedirebbe prima, e per tutti i file
dell'utente, non solo per quelli di NOVA. **Cosa costerebbe.** Provare che
Antigravity e Claude Code partano e si autentichino dentro il contenitore,
con le credenziali che tengono nel profilo dell'utente; poi la scelta, per
Dot, delle cartelle aperte.

## Piu' file sorvegliati

Nata col D410. **Cosa.** Aggiungere ai file con la copia buona `core.json`
del demone, le impostazioni di Gemini e di Antigravity (`.gemini/`), i
gruppi dei Dot, il registro delle azioni (`azioni.jsonl`, che scrive anche
il Python) e il precedente potato del registro delle decisioni. Il registro
delle decisioni e' fatto (D412). **Perche'.** Il compito 1.18 chiedeva anche di spegnere
l'attivita' delle app Gemini; questa volta il Dot ha solo letto
`.gemini/settings.json`. **Cosa costerebbe.** Per ogni file, trovare chi lo
scrive per conto di NOVA e fargli scrivere la copia; per i file di altri
programmi la copia non si puo' scrivere, e servirebbe un controllo diverso:
avvisare, non rimettere.

## La quota finita fuori dai compiti dei Dot

Nata col D414. **Cosa.** Aspettare la quota anche dentro un passo del
ricercatore, e per l'Architetto, l'APM e i giudici, che oggi vanno com'e'
andata. **Perche'.** Un piano che non si fa per la quota ferma il progetto
come un piano sbagliato. **Cosa costerebbe.** Per ognuno, capire cosa vuol
dire aspettare: un passo puo' aspettare dentro il compito, l'Architetto
lascerebbe il progetto in attesa invece che fermo; e una prova per ognuno.

## La chat del progetto mentre si lavora

Nata col D416. **Cosa.** Uno strumento con cui un Dot legge la chat del
progetto mentre lavora, non solo all'inizio del compito dopo. **Perche'.**
Una domanda a un altro reparto oggi trova risposta al compito seguente, e un
compito lungo non la vede. **Cosa costerebbe.** Uno strumento di sola
lettura nel collegamento MCP dei Dot, e la regola su quando guardarla, per
non farla leggere a ogni passo.

**Fatta col D420** (14 ottobre), senza strumento: la posta arrivata mentre il
Dot lavora entra nel messaggio del turno dopo, con qualunque cervello, e un
turno senza posta nuova resta com'e'. Resta qui com'era nata.

## Il collega che risponde coi suoi file

Nata col D419. **Cosa.** Quando un Dot chiede a un collega, far rispondere
il collega con la sua CLI e i suoi file, invece che col cervello grande
dalle sue consegne. **Perche'.** Un collega che ha fatto le misure sa cosa
c'e' nei suoi file meglio di quello che ne ha scritto nella consegna.
**Cosa costerebbe.** Un turno nella conversazione del collega mentre magari
sta lavorando: due turni insieme sulla stessa conversazione vanno messi in
fila, e il collega spende la sua quota per la domanda di un altro.

**Fatta col D421** (15 ottobre): il collega risponde lui, coi suoi file, fra
un turno e l'altro del suo lavoro o subito se e' libero, e chi chiede
aspetta. I due turni non vanno mai insieme: la domanda entra nel turno dopo.
Resta qui com'era nata.

## Le domande della revisione di fase

Nata col D419. **Cosa.** Lasciar chiedere anche alla revisione di fase e al
legale dell'APM, come al capo: una domanda al Dot che ha fatto il compito,
prima del giudizio. **Perche'.** Giudicano dalle consegne e senza mani,
come il capo prima del D419: quello che non vedono lo suppongono.
**Cosa costerebbe.** Le stesse righe del capo nelle domande dell'APM, e chi
risponde: il Dot del compito di cui si parla.

## AR chiesto una volta sola per un reparto occupato

Nata col D422. **Cosa.** Quando AR non trova un aiuto libero per un reparto
occupato, ricordarselo per un po', invece di richiederglielo al compito
dopo per lo stesso reparto. **Perche'.** Ogni richiesta e' una domanda al
cervello grande, e nella prova dell'APM, con due compiti per lo stesso Dot,
AR e' stato chiesto piu' di una volta. **Cosa costerebbe.** Un evento nel
diario del progetto («nessun aiuto per dati») con l'ora, e la regola su
quanto vale: fino al prossimo compito chiuso del reparto, o per un tempo.

## Una consegna che e' un pezzo di lavoro

Nata col D425. **Cosa.** Riconoscere una consegna che non e' una consegna:
il 15 ottobre quella di 1.35 cominciava con «Sto eseguendo la ripetizione
indipendente», ed e' stata presa come fatta. **Perche'.** Un compito chiuso
cosi' non ha i risultati, e chi viene dopo parte da niente. **Cosa
costerebbe.** Prima capire perche' e' successo (il turno della CLI finito a
meta', o il Dot che ha scritto e basta), poi un controllo dell'APM o del
capo, e una prova col caso.

## I compiti sulla scheda video senza il segno

Nata col D424. **Cosa.** Accorgersi di un compito che usa la scheda video
anche se l'Architetto non l'ha segnato con «(scheda video)». **Perche'.**
Uno alla volta vale solo per i compiti segnati: un segno dimenticato fa
tornare due misure insieme. **Cosa costerebbe.** Un controllo dell'APM sul
piano (un compito di misura di *dati* o *qualita* senza segno lo si chiede
all'Architetto), o un Dot che dice «uso la scheda» al primo turno e NOVA
che trattiene gli altri.

## I modelli locali spenti quando non servono, tutti

Nata col D426. **Cosa.** Fare per il modello di casa e per la voce locale
quello che il D426 fa per CLM: accesi quando servono, spenti dopo un po'
senza uso, e il modello di casa fuori dalla scheda durante una misura dei
Dot. **Perche'.** Gio, il 16 ottobre: quello che non si usa non deve stare
acceso. Il modello di casa, una volta acceso, resta acceso finche' il
demone non si chiude; Kokoro, la voce locale, resta in memoria (circa 600
MB) dopo il primo uso, se `voice.scarica_voce_dopo_s` e' 0, com'e' di serie.
**Cosa costerebbe.** Per il modello di casa: un'ora dell'ultimo uso in ogni
turno che lo chiede (anche quando ci si arriva salendo, che oggi non passa
da `assicura`), e una decisione con Gio su cosa fa la chat quando e' l'unico
cervello e c'e' una misura. Per Kokoro: un valore di serie diverso da 0, nel
Python e nel Rust insieme.

## Un compito che aspetta, non fatto

Nata col D427. **Cosa.** Uno stato «in attesa» per un compito che non puo'
andare avanti per una cosa che non dipende dal Dot, invece di «fatto».
**Perche'.** Il 16 ottobre 1.36 e 1.34 si sono chiusi «In attesa della
scheda video» come fatti, e il capo ha dato 8 scrivendo «non vale come
fatto». Il D427 toglie il caso piu' frequente (la decisione dell'utente),
non gli altri. **Cosa costerebbe.** Un esito in piu' fra quelli dei Dot, il
capo che lo puo' dire, e l'APM che lo rimette in coda quando la cosa
cambia.

## La scheda video vista da NOVA

Nata col D423. **Cosa.** Sapere da soli se la scheda video e' occupata, e
da chi, senza aspettare che il Dot lo scriva. **Perche'.** Un Dot che non
sa il nome del programma aspetta un quarto d'ora alla cieca, e uno che non
se ne accorge misura con la scheda occupata. **Cosa costerebbe.** I
contatori della GPU per processo, che su Windows ci sono, ma a PC fermo una
WebView ne segnava il 18%: serve un elenco di chi non conta e una soglia
misurata su piu' PC, o la memoria video usata per processo, da misurare.
Non `nvidia-smi --query-compute-apps`: il 15 ottobre, sul PC di sviluppo,
elencava ogni processo con un contesto grafico, dal browser a `explorer.exe`
(D425).

## La cartella dal vivo senza rileggere

Nata col D418. **Cosa.** Un osservatore del disco nel guscio che dice alla
pagina cosa e' cambiato, invece di rileggere ogni 2,5 secondi le cartelle
aperte. **Perche'.** Con molte cartelle espanse la rilettura cresce, e un
file nato in una cartella chiusa si vede solo come segno sulla cartella.
**Cosa costerebbe.** Una dipendenza nuova nel guscio (`notify`), un evento
Tauri verso la pagina, e una prova col guscio acceso.

## I non segreti per tutto il guardiano

Nata col D417. **Cosa.** Far valere l'elenco dei non segreti anche per la
memoria, il registro delle decisioni e il gemello Python. **Perche'.** Un
pezzo che Gio ha detto non segreto oggi resta in chiaro solo nelle domande ai
giudici; altrove il guardiano lo rifiuta ancora. **Cosa costerebbe.** Passare
l'elenco a ogni chiamata del guardiano, nelle due meta' di NOVA, con le prove
gemelle.

## Sapere quale Dot ha toccato un file

Nata col D410. **Cosa.** Con piu' Dot al lavoro, dire quale ha cambiato un
file di NOVA. **Perche'.** Oggi non si accusa nessuno, e il compito di chi
l'ha fatto risulta andato. **Cosa costerebbe.** Su Windows, il registro di
controllo degli accessi ai file (SACL) col processo che scrive, e il
processo ricondotto alla CLI del Dot; oppure un Dot alla volta mentre
qualcuno lavora con le mani sue.

## Nova, pensaci tu

Chiesta da Gio il 12 ottobre, bozza mandata il 12. **Cosa.** Una modalita'
che Gio accende («Nova, pensaci tu») e spegne («sono tornato»): Nova
risponde alle «Domande per te» dei piani e accetta le note del legale,
dice cosa ha deciso e perche', e Gio le cambia quando torna. Mai i soldi,
mai le decisioni segnate «solo tu», mai il sistema. **Perche'.** Un
progetto non si ferma ogni due minuti per una domanda che ha una risposta
ovvia. **Cosa costerebbe.** Un interruttore nella configurazione e nel
pannello, una domanda al giudice senza mani per ogni domanda del piano,
un evento `deciso` nel diario del progetto, `decisioni.md` nella sua
cartella, e il segno `[solo tu]` nel formato del piano. Aspetta le risposte
di Gio alle cinque domande della bozza.

## La VRAM dei Dot nelle impostazioni

Nata la notte del 17 ottobre, supervisionando S0ex1. **Cosa.** Un valore
di NOVA per quanta memoria video possono usare le misure dei Dot, e da
quanta memoria occupata la scheda si considera di qualcun altro. **Perche'.**
Oggi sono regole del piano: la soglia di 2.000 MiB l'aveva scritta
l'Architetto nel compito 1.36, e col client di League aperto la scheda
segnava fra 2.115 e 2.983 MiB: la misura avrebbe aspettato tutta la notte. Gio ha deciso: occupata sopra 4
GB, 12 GB per i Dot; l'ho detto io all'Architetto, e lui l'ha messo nel
piano. Un valore che decide l'utente non dovrebbe dipendere da come lo
riscrive un Dot. **Cosa costerebbe.** Due chiavi in `dots`, il pannello, e
la regola nel prompt dell'Architetto e dei Dot di misura letta da li'.

## «CHIEDO A» col nome dell'utente

Nata la notte del 17 ottobre, col primo uso del D427. **Cosa.** Accettare
come destinatario anche il nome dell'utente («CHIEDO A Gio: ...»), o
leggere solo la prima parola dopo «CHIEDO A». **Perche'.** Alle 07:26 il
Dot di ricerca ha scritto «CHIEDO A gio di valutare la proposta...:»: il
nome e' stato preso fino ai due punti, e la domanda e' tornata indietro con
l'elenco di chi si puo' chiamare. Alle 07:30 ha richiesto bene a `utente`:
quattro minuti persi, ma un modello piu' piccolo poteva non capirlo.
**Cosa costerebbe.** Il nome dell'utente dalla configurazione in
`a_chi_si_chiede`, o un analizzatore che si ferma alla prima parola, con
le prove di `nova_dot::domande`.

## Il cervello per una revisione

Nata la notte del 17 ottobre. **Cosa.** Guardare chi sceglie il cervello
per i compiti di revisione, e se il piu' piccolo basta. **Perche'.** La
revisione di fine fase 1 di S0ex1 (1.9) e' andata alle 04:09 col cervello
«orchestra», il gradino piu' basso, e ha preso 7. Non so ancora se e' un
problema: la revisione chiude una fase intera, e il cervello che la fa
decide se si va avanti. **Cosa costerebbe.** Prima una misura: il diario
dei passi di 1.9, chi ha scelto il gradino e perche'; poi, se serve, un
gradino minimo per le revisioni, come per le categorie che salgono.

## Il taglio della conversazione per le CLI

Nata col D429. **Cosa.** Tagliare la conversazione di un Dot che lavora con
una CLI sul contesto della CLI, non su quello del modello di casa.
**Perche'.** Prima di ogni turno a una CLI, NOVA taglia la conversazione
salvata con il conto del modello di casa (circa 16.000 token meno gli
schemi degli strumenti, che a una CLI non vanno), e il taglio resta: i
messaggi tolti spariscono anche dal disco. Alla CLI poi vanno comunque solo
gli ultimi 6 messaggi. Il 17 ottobre la risposta di Gio a ricerca e' sparita
cosi'; il D429 la porta a ogni passo, ma il resto della conversazione si
perde allo stesso modo. **Cosa costerebbe.** Un tetto per ogni gradino in
`MondoVero::taglia`, e una misura di quanto contesto hanno davvero le CLI
che NOVA usa.

## Togliere un compito in coda

Nata col D429. **Cosa.** Un modo, dall'harness e da Nova, di togliere un
compito affidato che non e' ancora cominciato. **Perche'.** Il 17 ottobre la
risposta di Gio a ricerca e' diventata il compito 11, e non si poteva
togliere: `dot.ferma` ferma solo quello in corso. **Cosa costerebbe.** Uno
stato in piu' per i compiti, una capacita' solo della persona, e il bottone
nella scheda.

## Un modello apposta per la frase di risveglio

Nata il 26 novembre, col D447. **Cosa.** Oggi la frase di risveglio si
riconosce sul testo che whisper trascrive: ogni frase detta in casa si
trascrive, e si guarda se comincia con la frase. Un modello di richiamo
(openWakeWord, o simili) riconosce il suono della frase senza trascrivere
il resto. **Perche'.** Sbaglia meno nei due versi, costa meno di whisper
sempre acceso, e quello che si dice in casa non passa nemmeno da un
trascrittore. **Cosa costerebbe.** Un modello addestrato sulla frase scelta
(per «Brilla Nova» non ce n'e' uno pronto: va addestrato, con voci
sintetiche), ONNX Runtime c'e' gia'; e la frase non sarebbe piu' libera, a
meno di tenere whisper come ripiego per le frasi senza modello.


## Il portale: quello che non c'e' ancora

Nate il 27 novembre, col D448.

**Il gettone che non viaggia.** *Cosa.* Oggi il dispositivo entra mandando
il suo gettone dentro il canale cifrato. Potrebbe invece dimostrare di
averlo, firmando con il gettone un numero scelto dal PC e legato a quel
canale. *Perche'.* Chi rubasse la chiave del certificato del PC potrebbe
mettersi in mezzo e leggere il gettone; cosi' non lo leggerebbe mai.
*Cosa costerebbe.* Un HMAC e l'esportatore di chiavi di TLS, da tutte e due
le parti, e un saluto in due passi.

**I dispositivi fra i file sorvegliati.** *Cosa.* `portale/dispositivi.json`
con la sua copia buona, come `config.json` (D410). *Perche'.* Un programma
che scrive dove vuole potrebbe aggiungerci un dispositivo suo; il demone lo
leggerebbe alla prossima accensione. *Cosa costerebbe.* I file sorvegliati
oggi stanno direttamente nella cartella di NOVA: va insegnata a
`intoccabili` una sottocartella.

**Cosa puo' chiedere un dispositivo.** *Cosa.* Oggi un dispositivo abbinato
chiede tutto quello che chiede la finestra del PC. Un dispositivo potrebbe
avere un livello: solo voce e chat, oppure tutto. *Perche'.* Un tablet in
cucina non deve poter fare quello che fa chi siede al PC. *Cosa
costerebbe.* Il livello nella riga del dispositivo, e un controllo sul
metodo prima di servirlo.

**Fuori casa senza aprire porte.** *Cosa.* Una rete privata fra il PC e il
dispositivo (WireGuard, Tailscale): l'indirizzo del PC su quella rete si
scrive in `portale.indirizzi`, e finisce nell'invito. *Perche'.* Il portale
non va esposto su internet: una porta aperta sul router la trovano tutti.
*Cosa costerebbe.* Niente codice; un programma in piu' sul PC e sul
dispositivo, e per Tailscale un account, che decide Gio.

## Il tablet: quello che non c'e' ancora

Nate il 27 novembre, col D449.

**Inquadrare il codice dal programma.** *Cosa.* Oggi l'invito si incolla, o
si apre come indirizzo da un lettore di codici. Il programma potrebbe
inquadrare il QR da se', con la videocamera. *Perche'.* Su un tablet che e'
solo NOVA non c'e' un altro programma che legga i codici. *Cosa
costerebbe.* I fotogrammi della videocamera e un lettore di QR in Rust
(`rqrr`), piu' il permesso della videocamera.

**Il discorso del PC sul tablet.** *Cosa.* Sul tablet si vedono lo stato
dell'orb, la voce dal vivo e quello che si scrive dal tablet. Quello che si
dice o si scrive al PC no: la cronologia la tiene il guscio, non il demone.
*Perche'.* Chi passa dal PC al tablet vuole ritrovare il discorso. *Cosa
costerebbe.* Portare la cronologia nel demone, con un evento per ogni
battuta, e far leggere quella a tutti e due gli schermi.

**Staccare il tablet dal tablet.** *Cosa.* Un comando nella pagina per
togliere l'abbinamento. Oggi si toglie dal pannello del PC, con «Dimentica».
*Perche'.* Per dare il tablet a qualcun altro senza passare dal PC. *Cosa
costerebbe.* Poco: un comando, e chiudere il collegamento aperto.

**La tastiera che stringe invece di spostare.** *Cosa.* Sul tablet, con la
tastiera aperta, il sistema sposta tutta la finestra verso l'alto, e in
orizzontale l'orb esce in parte dallo schermo finche' si scrive. La
finestra potrebbe invece stringersi, e la pagina ridisporsi nello spazio
che resta. *Perche'.* Mentre si scrive si vedrebbe ancora cosa sta facendo
NOVA. *Cosa costerebbe.* Il modo della tastiera nel progetto Android
(`adjustResize`), che oggi Tauri rigenera: va fissato dove non lo perda.

**NOVA da cui non si esce.** *Cosa.* Sul tablet le barre di Android tornano
un attimo strisciando dal bordo, e da li' si arriva alle Impostazioni. NOVA
potrebbe essere la padrona del dispositivo e tenerlo bloccato su di se'.
*Perche'.* Un dispositivo che e' solo NOVA non deve poter finire altrove
per sbaglio. *Cosa costerebbe.* Un pezzo di codice Android (il ricevitore
dell'amministratore e il blocco sull'attivita'), e l'abbinamento come
padrone dal cavo, che si puo' fare solo su un tablet senza account.

**Un WebView aggiornato sul tablet.** *Cosa.* Dopo il ripristino il WebView
del Tab A8 e' tornato quello di fabbrica, la versione 120 del 2023; prima
era la 157. Senza il negozio di Google non si aggiorna da solo. *Perche'.*
La finestra di NOVA e' il WebView: le correzioni di sicurezza passano di
li'. *Cosa costerebbe.* Scaricare il pacchetto del WebView e installarlo
dal cavo, ogni tanto; o riaccendere solo per quello il negozio.

**L'orb registrato.** *Cosa.* Invece di disegnare l'orb dal vivo sul
tablet, registrarlo fuori linea a tutta qualita', stato per stato, in
filmati che girano in tondo, e sul tablet riprodurli. L'ha proposto Gio il
28 novembre, e lo stesso giorno l'ha scartato per il disegno leggero
(D453): «meglio non complicarsi troppo la vita». *Perche'.* Sarebbe l'orb
pieno, a 56 passi, anche su una scheda video piccola. *Cosa costerebbe.*
Il registratore era scritto (un orologio finto che fa avanzare l'orb un
trentesimo di secondo alla volta, e la coda di ogni giro sciolta
sull'inizio); restavano i passaggi da uno stato all'altro, il livello
della voce che dal vivo muove l'orb e in un filmato no, e un filmato per
ogni misura di schermo, per otto stati.

**Il freno a riposo, ma solo a batteria.** *Cosa.* Il D452 a riposo
disegnava l'orb una volta ogni 120 ms; Gio l'ha visto andare a scatti e il
D454 l'ha tolto. Si potrebbe rimetterlo solo quando il tablet non e' sotto
carica. *Perche'.* Senza freno la scheda video lavora sempre: attaccato
alla porta USB del PC il tablet passava da 236 a 492 mA di scarica. A
batteria lo schermo si spegne comunque dopo dieci minuti. *Cosa
costerebbe.* La finestra sa gia' se e' sotto carica (ci tiene acceso lo
schermo): dovrebbe dirlo alla pagina, e l'orb avrebbe di nuovo due
andature. Da fare solo se Gio lo vuole: a scatti non gli e' piaciuto.

**Il microfono del tablet solo quando c'e' suono.** *Cosa.* Oggi il tablet
manda il microfono al PC sempre, anche nel silenzio (D455): circa 345 kbit
al secondo. Potrebbe mandare solo quando sente qualcosa. *Perche'.* In casa
non pesa; fuori casa, sulla rete del telefono, sono piu' di 150 MB l'ora. *Cosa
costerebbe.* Una regola sul tablet che decide cos'e' suono, col secondo
prima (la parola di risveglio comincia sotto la soglia) e la coda dopo, e
sul PC un modo di ritagliare la frase che non misuri il fondo della stanza
dai primi pezzi che arrivano: e' il punto dove si perde la frase di
risveglio, e va provato con voci vere.

**La pulizia del microfono del tablet.** *Cosa.* La conversazione dal vivo
pulisce il microfono del PC dal rumore (D446); quello del tablet no.
*Perche'.* Il tablet sta in una stanza, lontano dalla bocca: di rumore ne
sente di piu' di una cuffia. *Cosa costerebbe.* RNNoise lavora a 48 kHz e i
pezzi arrivano a 16: o il tablet manda a 48 (tre volte i dati), o si prova
se pulire una voce riportata a 48 funziona lo stesso.

**La voce del tablet nel pannello.** *Cosa.* Nella scheda Portale, per ogni
dispositivo: se ascolta, una barra di quanto sente, se toglie l'eco, e un
pulsante «Prova l'altoparlante» che suona la nota o il parlato finto. Il
demone lo sa gia' dire e fare (`portale/stato`, `portale/suona`, D457 e
D460). *Perche'.* Oggi chi non sente il
tablet non ha modo di capire se e' il volume, il microfono o la rete.
*Cosa costerebbe.* Tre righe nella scheda e le loro traduzioni.

**Insegnare la stanza al tablet.** *Cosa.* Il tablet toglie l'eco da se'
(D460), ma deve prima imparare la stanza: gli serve una dozzina di secondi
di voce, ogni volta che riapre il microfono, e fino ad allora a NOVA non
si parla sopra. Potrebbe impararla prima che serva: un suono breve e largo
(un soffio, non una nota) appena si collega al PC, o all'inizio di ogni
conversazione, dove farebbe anche da «ti ho sentito». *Perche'.* La prima
risposta dopo ogni ricollegamento e' proprio quella che oggi non si puo'
interrompere. *Cosa costerebbe.* Misurare se un secondo di rumore basta
(un rumore largo insegna piu' in fretta di una voce, ma quanto non lo so);
e un suono in casa ogni volta che il PC si risveglia, anche di notte: lo
decide Gio.

**La soglia della guardia dell'eco.** *Cosa.* La guardia lascia passare,
mentre NOVA parla dal tablet, quello che supera 0,01 (D460). Il numero
viene dall'eco misurata con un parlato finto; quanto forte arriva una
persona che le parla sopra, dopo che il tablet ha tolto l'eco, non e'
misurato. *Perche'.* Troppo alta, bisogna alzare la voce per fermarla;
troppo bassa, a volume massimo si interrompe da sola. *Cosa costerebbe.*
Leggere il conto che la guardia lascia nel registro dopo le prime
conversazioni di Gio, e spostare un numero. La prima, il primo dicembre:
una interruzione riuscita e nessuna da sola, ma l'eco rimasta e' arrivata
a 0,010, cioe' alla soglia; con una voce vera resta venti volte l'eco del
parlato finto. Serve sapere anche quanto forte arriva chi le parla sopra:
il conto oggi dice quanti pezzi sono passati, non quanto erano forti.

**Un gradino che fallisce subito sale al successivo.** *Cosa.* Il primo
dicembre il gradino «rapido» falliva in due secondi a ogni turno (un
modello sparito, D461), e sotto c'era il gradino «difficile», pronto. Il
turno non e' salito: ha detto l'errore. Per un errore che non dipende
dalla domanda (il programma non parte, il modello non c'e') si potrebbe
salire da soli, dicendolo. *Perche'.* Chi parla a NOVA vuole la risposta;
quale motore l'ha data gli interessa dopo. *Cosa costerebbe.* Distinguere
gli errori che vale la pena di portare al gradino sopra da quelli che no
(la quota, un rifiuto), e un gradino sopra che pesa sulla quota: lo decide
Gio.

**Quanto consuma il tablet in modo «comunicazione».** *Cosa.* Con l'audio
aperto come una chiamata (D460) il sistema del tablet tiene alto il
processore: nel registro di Android c'e' un blocco per il VoIP rinnovato
ogni mezzo minuto. Non e' misurato quanto costa. *Perche'.* Il tablet e'
sempre acceso; attaccato alla USB del PC si scaricava gia' (D454).
*Cosa costerebbe.* Una misura della corrente a batteria, prima e dopo; e
se costa troppo, aprire il microfono in quel modo solo a conversazione
aperta, che vuol dire riaprirlo a ogni risveglio.

**Un tablet che sente la stanza.** *Cosa.* Il microfono del tablet prende
tutte le voci della stanza, e il guadagno le porta al livello di chi parla
vicino: la conversazione dal vivo le sente tutte. Il 29 novembre e' la
causa piu' probabile di una conversazione chiusa a meta' (D459). Si puo'
limitare il guadagno per l'orecchio lontano, o mandare al modello solo chi
parla abbastanza forte da essere davanti al tablet. *Perche'.* Una cosa in
salotto sente la televisione. *Cosa costerebbe.* Una soglia da tarare con
voci vere, col rischio opposto: non sentire chi parla da tre metri.

**La risposta arrivata tardi.** *Cosa.* Se la conversazione dal vivo
finisce per un errore con una richiesta a NOVA in corso, la risposta
arriva e non la dice nessuno (il registro lo scrive, D459). Potrebbe dirla
la voce del PC, o restare scritta nella chat. *Perche'.* Chi ha chiesto ha
aspettato per niente. *Cosa costerebbe.* Decidere da dove esce una voce
quando la conversazione non c'e' piu'.

## Gli strumenti indicati da Gio l'11 dicembre

Undici nomi, repository o skill, che Gio ha chiesto di segnare. Per
ognuno: cos'e' (letto l'11 dicembre dalle loro pagine, non provato), cosa
se ne prende, cosa costerebbe.

**Come si prendono**, detto da Gio lo stesso giorno, e vale per tutti: di
quei programmi non si prende il codice per avvolgerlo. Si guarda cosa
serve e ha senso avere in NOVA, e lo si scrive in NOVA: sono
un'ispirazione, non un copia e incolla. **Niente MCP**: nessuno di questi
entra come server di altri a cui NOVA si collega. E lo strumento d'attacco
serve a provare la sicurezza di NOVA mentre la si sviluppa, non ad
aggredire: e' una regola, scritta anche in `CONTRIBUTING.md`.

**Flectar Mail** (`flectar/mail`). *Cos'e'.* Un programma di posta,
calendario e contatti scritto in Rust, leggero (circa 20 MB di memoria a
riposo), con IMAP, JMAP e CalDAV; AGPL-3.0, ancora in alfa. *Cosa se ne
prende.* L'idea che la posta si legge parlando coi protocolli, senza
passare da una pagina: il primo dicembre Gio ha chiesto a NOVA se aveva
posta nuova, e NOVA l'ha cercata nel browser. Una capacita' di NOVA che
chiede alla casella «cosa c'e' di nuovo» (IMAP, o JMAP dove c'e'), con le
credenziali nel suo archivio. *Cosa costerebbe.* Un lavoro a se': gli
accessi di Gmail e di Outlook vogliono una registrazione propria, e
leggere la posta di qualcuno e' la cosa piu' delicata che NOVA farebbe.
Prima leggere e contare; scrivere e mandare, dopo e sotto conferma.

**Vulnerator AI** (`irraz/vulnerator-ai`). *Cos'e'.* Un agente che fa
prove di intrusione da solo, a giri: osserva, si orienta col catalogo
ATT&CK, decide, agisce. *Cosa se ne prende.* Il metodo, per le prove di
sicurezza durante lo sviluppo: per ogni porta di NOVA (il portale, la
pipe, i permessi dei Dot, quello che arriva da fuori come testo) un elenco
di cosa proverebbe uno che vuole entrare, e una prova che lo fa davvero
contro un demone di prova, a ogni commit che tocca quella porta. Una
parte c'e' gia', sparsa (chi non saluta resta fuori, il codice che si
butta dopo cinque sbagli, il pezzo troppo lungo); manca l'elenco, e manca
chi lo scorre apposta. *Cosa costerebbe.* Scrivere l'elenco porta per
porta, e una cartella di prove sua (`prove/sicurezza/`). Si punta solo su
NOVA, sul PC di sviluppo, contro un demone che la prova accende e spegne.

**Jellykit** (`jellykit.net`). *Cos'e'.* Un sito con 567 piccoli strumenti
che girano nel browser: PDF, immagini, JSON e CSV, conversioni. *Cosa se
ne prende.* L'elenco, come lista della spesa: quali piccoli lavori sui
file la gente chiede piu' spesso (unire e dividere un PDF, ridurre
un'immagine, passare da CSV a JSON). NOVA oggi per ognuno si scrive uno
strumento in Python al momento. Quelli che tornano possono diventare
capacita' sue, sul PC, senza che un file esca. *Cosa costerebbe.* Poco per
ognuno; il rischio e' farne cinquecento. Si comincia da quelli che Gio
chiede davvero, contati nel registro delle azioni.

**Harness² di Google Research** (`google-research/harness2`). *Cos'e'.*
Un programma di ricerca che migliora da solo quello che sta intorno a un
modello fermo: istruzioni, strumenti, memoria. Dentro un compito prova due
varianti e tiene la migliore; fra un compito e l'altro scrive le lezioni.
I guadagni che dichiara sono suoi, non verificati da altri. *Cosa se ne
prende.* L'idea, in piccolo: sui banchi di NOVA (le domande di
`QualeCervello`, la prova del compito dei Dot) far correre due versioni
delle istruzioni sullo stesso compito e tenere quella che si comporta
meglio, invece di ritoccarle a mano dopo ogni guasto. E le lezioni fra un
compito e l'altro, che per i Dot in parte ci sono (il loro vault). *Cosa
costerebbe.* Ogni confronto raddoppia i turni: sulla quota di un
abbonamento va fatto di rado, e su compiti corti.

**ClickUp.** *Cos'e'.* Il programma per progetti e compiti. *Cosa se ne
prende.* Com'e' fatta una vista «cosa ho da fare oggi»: NOVA ha i compiti
dei Dot, le automazioni e i promemoria in tre posti, e nessuno che li
metta in fila. *Cosa costerebbe.* Una capacita' che li legge tutti e tre
e risponde in una lista. Parlare col ClickUp vero, per chi ci tiene i
lavori, sarebbe un'altra cosa: una capacita' sulla sua API, con la chiave
nell'archivio, se e quando serve a Gio.

**Meeting notes** (una skill, per esempio `claude-office-skills`). *Cos'e'.*
Un foglio di istruzioni che trasforma appunti o una trascrizione in un
verbale: decisioni, cose da fare, chi le fa. *Cosa se ne prende.* La forma
del verbale, riscritta come ricetta di NOVA. NOVA trascrive gia' la voce
sul PC: da una riunione registrata al verbale manca solo quella. *Cosa
costerebbe.* Poco: e' testo. Registrare una riunione vuole il consenso di
chi parla, e quello non e' codice.

**OpenMontage** (`calesthio/OpenMontage`). *Cos'e'.* Un sistema che fa un
video da una richiesta, a tappe: ricerca, copione, materiali, montaggio,
con un tetto di spesa. *Cosa se ne prende.* Le tappe, come piano tipo di
un progetto dei Dot che consegna un video, e l'idea del tetto di spesa
dichiarato prima di cominciare. *Cosa costerebbe.* Il montaggio vero lo fa
FFmpeg, che e' un programma e si lancia; generare video sul PC vuole la
scheda video, che e' una sola e i Dot gia' se la contendono.

**diagram-design** (`cathrynlavery/diagram-design`). *Cos'e'.* Una skill
che disegna uno schema per richiesta, in un file HTML con SVG, coi colori
di chi lo chiede. *Cosa se ne prende.* Le sue regole di disegno (un solo
file che si apre da solo, pochi colori, le scritte dentro i riquadri), come
ricetta: i rapporti dei Dot e i documenti di NOVA non hanno una figura.
*Cosa costerebbe.* Una ricetta e una prova che il file prodotto si apre e
ha quello che deve avere.

**Superpowers** (`obra/superpowers`). *Cos'e'.* Un metodo di lavoro per
gli assistenti che programmano, scritto come skill: prima la prova e poi
il codice, la ricerca della causa prima della correzione, le attese su
una condizione invece che su un tempo, la verifica prima di dire «fatto».
*Cosa se ne prende.* Le regole che ai Dot che programmano mancano,
riscritte nelle parole di NOVA dentro il testo dei loro compiti. Tre sono
gia' le regole di questo progetto; quella sulle attese serve subito, per
le prove che cadono a macchina occupata. *Cosa costerebbe.* Misurare se le
consegne migliorano: il banco c'e', la prova del compito (D445).

**Paperclip** (`paperclipai/paperclip`). *Cos'e'.* Un programma che
organizza squadre di agenti come un'azienda: organigramma, compiti,
bilanci, approvazioni. *Cosa se ne prende.* Quello che hanno risolto e ai
Dot manca, a cominciare dal bilancio per agente: oggi un Dot sa quanto
tempo ha, non quanto puo' spendere. *Cosa costerebbe.* Leggere come
l'hanno fatto, e una voce in piu' nel piano dell'azienda dei Dot (D385).

**OpenSEO** (`every-app/open-seo`). *Cos'e'.* Uno strumento per la SEO:
parole chiave, posizioni, verifiche di un sito. *Cosa se ne prende.* La
verifica di un sito, che non vuole dati a pagamento: NOVA ha un browser, e
puo' girare le pagine di un sito e dire cosa manca (titoli, descrizioni,
collegamenti rotti). *Cosa costerebbe.* Un compito tipo per un Dot. Le
parole chiave e le posizioni vengono da un servizio a consumo: una spesa
vera, e quella la decide Gio.

## RScode (prima VSRustium), per la parte del codice dell'harness

Indicato da Gio il 13 dicembre: «utilissimo per l'harness, proprio per la
parte code». Prima col nome VSRustium, poi RScode: e' lo stesso progetto
dello stesso autore (`rokartur/rscode`; il suo README si intitola ancora
«VSRustium»), anche se di un cambio di nome le pagine non dicono niente.
Segnato a PC spento, per non perderlo. Letto quel giorno dal README del
repository (in una copia dell'11 dicembre) e dal sito `rscode.app`; non
provato, e il resto del repository non l'ho aperto. Vale la regola degli
strumenti dell'11 dicembre: se ne prende l'idea e la si scrive in NOVA, non
il codice, e niente MCP.

**Cos'e'.** VS Code rifatto come programma nativo in Rust, su GPUI: non e'
un fork. Il banco di lavoro, l'editor e i servizi sono in Rust; le
estensioni di VS Code girano senza modifiche nel loro extension host, su
Bun, e si prendono da Open VSX; il terminale e' fatto con `libghostty-vt`.
Licenza Apache-2.0. Lasciate fuori apposta le funzioni di IA, i servizi di
Microsoft, la telemetria e il lavoro in remoto. L'hanno scritto degli
agenti, in 1.997 sessioni dal 23 novembre all'11 dicembre, controllando
pezzo per pezzo contro l'originale: un registro (`port/ledger.md`) con una
riga per ogni cartella di VS Code, tutte segnate «1:1», dove «1:1» vuol
dire che passano le prove dell'originale o un controllo che ha un nome.

Le due pagine non dicono le stesse cose, e lo segno. Il README parla di
VS Code 1.148.0 e di 439 parti, il sito di 1.150.0 e di 442. **Su Windows**
il README dice «in progress», con quel lavoro al 2%; il sito offre una
«pre-release» per x64 e arm64, come installatore non firmato e come `.zip`
portatile. Per macOS le versioni sono firmate; per Linux e' un'anteprima.

**Perche'.** Nell'harness il codice si scrive in Monaco, dentro la finestra
web del guscio (D336). Le cose che se ne possono prendere sono tre, e Gio
non ha ancora detto quale intende: va chiesto prima di lavorarci.

- **Le estensioni di VS Code fuori da VS Code.** Come fanno girare
  l'extension host senza Electron. Sarebbe la strada per avere
  nell'harness quello che in VS Code fanno le estensioni, senza
  riscriverlo.
- **Un editor nativo in Rust** al posto di Monaco nella finestra web: come
  hanno fatto il modello del testo, la vista e il cursore.
- **Il metodo.** Un registro delle parti, e per ognuna una prova che dice
  se e' uguale all'originale: e' un modo di far lavorare degli agenti su un
  lavoro lungo e di sapere a che punto sono. Ai Dot che programmano manca.

**Cosa costerebbe.** Prima leggere il repository vero: `CONTRIBUTING.md`,
`port/notes.md`, `port/ledger.md`. Provarlo sul PC di sviluppo vuol dire
metterci un programma non firmato, in pre-release: lo decide Gio. Due cose
da pesare prima di tutto: GPUI disegna da se' la sua finestra e il guscio
di NOVA e' una finestra web, e non so se e come le due stanno insieme; e
l'extension host vuole Bun accanto a NOVA, un programma in piu' da portare,
quando per i Dot il 7 ottobre si era deciso «niente Node ne' Docker».

## La CLI accesa: quello che non c'e' ancora

Dal D462 Antigravity resta accesa fra una domanda e l'altra. Tre cose
restano fuori.

**La risposta mentre arriva.** *Cosa.* Accesa, la CLI racconta il turno a
eventi, coi pezzi di testo man mano; NOVA li legge e li butta, e mostra la
risposta quando e' finita. Potrebbe mostrarla, e dirla a voce, mentre
arriva. *Perche'.* Quattro secondi e mezzo prima di vedere qualcosa restano
quattro secondi e mezzo; per una risposta lunga, vedere la prima frase dopo
due cambia l'attesa piu' di qualunque altro taglio. *Cosa costerebbe.* Un
evento per i pezzi fino alla finestra, e alla voce una regola per quando
cominciare a parlare (una frase finita, non mezza parola). Un pezzo gia'
detto non si ritira, se poi il turno fallisce.

**Accenderla prima della domanda.** *Cosa.* La prima domanda dopo una
pausa lunga costa ancora sette-otto secondi, perche' la CLI e' spenta. Si
puo' accendere quando NOVA sente il suo nome, o quando si apre la finestra
per scrivere: per essere pronta le servono 1,8 secondi, meno di quelli che
servono a dire la domanda. *Perche'.* A voce la prima domanda e' quasi
sempre anche l'unica. *Cosa costerebbe.* Poco codice; un programma da 200
MB acceso a ogni risveglio sbagliato, e di quelli ce ne sono.

**Per le altre CLI.** *Cosa.* Il campo `accesa` e' di tutte, ma la lingua
che NOVA parla e' quella di Antigravity. Codex, Gemini e Qwen hanno modi
loro di restare accesi, o un protocollo comune (ACP, che anche Antigravity
offre). *Perche'.* Chi ha un altro abbonamento paga lo stesso avvio a ogni
domanda. *Cosa costerebbe.* Per ognuna, provare cosa sa fare davvero, come
si e' fatto con Antigravity: il nome dell'evento giusto non era scritto da
nessuna parte.

## Un comando che legge non cerca i modelli sul disco

**Cosa.** Ogni comando di `python -m nova` passa da `_prepare_config`, che
se nella configurazione manca il modello lo cerca sul disco, con un tetto
di venti secondi. Misurato l'11 dicembre sul PC di sviluppo con una
configurazione vuota: venti secondi a comando, tre volte di fila, anche
per chiedere solo le statistiche della memoria. I comandi che leggono e
basta potrebbero saltare la ricerca.

**Perché.** Chi non ha un modello sul PC (usa Claude Code, o un'altra CLI)
aspetta venti secondi a ogni comando, per sempre.

**Cosa costerebbe.** Poco: dire quali comandi completano la configurazione
e quali no. Riguarda solo il Python da riga di comando, che il guscio non
chiama piu': per questo e' un'idea e non una voce del piano.

## La cassa come hotspot: quello che non c'e' ancora

Dal 21 dicembre una cassa Bluetooth col vivavoce fa da orecchio e da bocca
di NOVA (D464, e la voce 17 del piano coi numeri). Cose che la renderebbero
migliore, nessuna decisa.

**L'uscita scelta, come il microfono.** Fatta col D465. Resta da sentire
cosa fa il Bluetooth quando l'uscita di NOVA e il suo microfono sono della
stessa cassa e l'audio di Windows va altrove.

**La guardia dell'eco anche sul PC.** *Cosa.* La guardia che decide se a
NOVA si puo' parlare sopra (D460) oggi c'e' solo per i dispositivi del
portale; sul PC la conversazione dal vivo parte «interrompibile» e basta,
perche' si pensava alle cuffie. *Perche'.* Con una cassa il microfono
sente NOVA: poco (0,035-0,043 di picco contro 0,056 della voce di Gio), ma
abbastanza da sembrare parlato. *Cosa costerebbe.* La guardia c'e' gia':
va messa davanti al microfono del PC quando l'uscita non e' una cuffia, e
tarata con una conversazione vera; come si sa che non e' una cuffia e' la
parte da pensare.

**L'ora anche a risveglio.** *Cosa.* «Nova, che ore sono» potrebbe avere
risposta dal demone senza aprire una conversazione dal vivo. *Perche'.* E'
la domanda piu' corta che c'e', e oggi apre un collegamento con un
servizio fuori. *Cosa costerebbe.* Poco codice, ma e' un elenco di frasi
riconosciute a mano: la strada che con le fermate si e' tenuta corta
apposta.

## Portfolio, Kaggle, Netlify: cose che NOVA dovrebbe saper usare

Chieste da Gio il 22 dicembre («voglio vedere se e' capace di tenere
aggiornato il mio portfolio, usare Kaggle, usare Netlify ecc.»; ha scritto
«netfly», e credo che sia Netlify), da segnare per il momento. Niente di
deciso, e niente ancora letto o provato: quello che segue e' da dove
partirei.

**Cosa le accomuna.** NOVA ha gia' i pezzi: il browser, i comandi, i file,
l'harness, e i Dot per un lavoro lungo. Quello che manca e' un compito
finito dall'inizio alla fine su un servizio di altri, con un accesso vero e
qualcosa che poi si vede da fuori. E' anche la prova onesta di quanto valgono
i Dot: il risultato si apre e si guarda.

**Il portfolio.** *Cosa.* NOVA guarda i progetti di Gio (il primo e' lei
stessa: commit, piano, diario), propone cosa aggiungere o correggere sul
sito, e lo fa vedere come confronto; pubblica quando lui dice di si'.
*Perche'.* E' un lavoro che torna, che nessuno ha voglia di fare, e che si
giudica in un'occhiata. *Cosa costerebbe.* Sapere dove sta il sito e com'e'
fatto; un'automazione a orario, che NOVA sa gia' fare, con un
compito nuovo.

**Netlify.** *Cosa.* Pubblicare un sito, prima come anteprima con un
indirizzo suo, poi in linea. *Perche'.* E' l'ultimo passo del portfolio, e di
ogni pagina che un Dot costruisce. *Cosa costerebbe.* Leggere la sua riga di
comando e cosa puo' fare un gettone di accesso, e se si puo' restringere a un
sito solo.

**Kaggle.** *Cosa.* Cercare e scaricare un insieme di dati, farci
un'analisi, provare una gara. *Perche'.* E' il mestiere del Dot dei
dati, e una gara da' un voto che non ha deciso NOVA. *Cosa
costerebbe.* Leggere la sua riga di comando, le regole di ogni gara (c'e' chi
le macchine non le vuole) e quanto spazio e quanta scheda video servono: il
PC di sviluppo sotto carico si spegne (voce 16 del piano).

**Le regole, per tutte e tre.** Il gettone sta dove stanno le altre chiavi,
non entra in un prompt ne' in un registro; pubblicare, consegnare a una gara
o cancellare qualcosa fuori dal PC si chiede ogni volta, perche' lo vedono
gli altri e non si annulla; niente spese senza Gio; e niente MCP, come per
gli strumenti dell'11 dicembre.
