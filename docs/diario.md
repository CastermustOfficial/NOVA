# Diario di lavoro

Il registro delle modifiche c'e' gia' ed e' `git log`. Questo documento serve
a un'altra cosa: **quello che si e' scoperto mentre si faceva**.

Un messaggio di commit dice cosa e' cambiato. Non dice che quella modifica e'
nata perche' provando un comando su una macchina vera si e' visto un
carattere sbagliato, ne' che il difetto peggiore di quel giro non era quello
che si stava cercando. Sono le cose che dopo sei mesi non si ricostruiscono
piu' - e sono quelle che insegnano dove guardare la volta dopo.

La regola: **ogni lavoro finisce qui**, con tre righe se e' andato liscio e
con di piu' se ha tirato fuori qualcosa. Anche gli errori, soprattutto quelli
fatti da chi scrive.

Le decisioni che ne escono vanno in [`architettura.md`](architettura.md),
sezione 7. La strada davanti sta in [`verso_la_beta.md`](verso_la_beta.md).

---

## 30 agosto 2026 — dall'alpha verso la beta

Ramo `ottimizzazione`, non pubblicato. Diciassette lavori, dal README in
inglese alla disinstallazione.

### Il punto di partenza: misurare prima di riscrivere

La richiesta era «piu' si scende a basso livello meglio e', idealmente tutto
in Rust». Prima di spendere mesi si e' costruito un banco
(`banco_prestazioni.py`) che misura i pezzi che girano a ogni turno **senza
il modello**.

| pezzo | mediana |
|---|---|
| memoria a grafo (136 nodi) | 25,3 ms |
| ricette (28 procedure) | 2,8 ms |
| schemi dei 60 tool | 0,14 ms |
| **totale Python, per turno** | **~28 ms** |

Avvio a freddo: 53 ms `import nova`, 206 ms con tutti i tool. A ogni chiamata
partono ~11.900 token: regole 3.681, schemi dei tool 6.635, contesto KB ~590,
ricette ~955.

**Cosa si e' imparato.** Riscrivere il Python in Rust risparmia ventotto
millisecondi su turni che ne durano migliaia: come progetto di *velocita'*
non sta in piedi. Guardando pero' la lista compatibilita', meta' delle voci
**spariscono** se sul PC dell'utente non c'e' piu' Python — le quattro
versioni da provare, i diritti di amministratore, SmartScreen su ventisette
pacchetti pip, i 206 ms di import, i traceback che un `Result` non produce.
Il porting e' un progetto di **distribuzione e robustezza**. Detto cosi' vale
i mesi che costa; detto come «per andare piu' veloce», no.

**Cosa si e' scoperto e non si cercava.** Il prefisso del prompt era gia'
cache-friendly: contesto KB e ricette stanno in coda alla domanda, non nel
messaggio di sistema. Sono ~10.300 token stabili che llama.cpp riusa, contro
~1.500 rielaborati per turno. Quella scelta vale piu' di qualunque
riscrittura, e va protetta: chiunque sposti quei blocchi nel prompt di
sistema fa dieci volte il danno che qualunque ottimizzazione ripara.

### Nessuno sparisce in silenzio (`nova/guasti.py`)

NOVA gira sotto `pythonw`: non ha una console. Un errore non gestito non
finiva **da nessuna parte** — il programma si chiudeva e basta, e all'utente
non restava niente da raccontare a nessuno.

Due cose in un modulo. Tradurre: «PermissionError: [Errno 13]» non e' un
messaggio, e' il nome di una classe. E tenere la rete: `sys.excepthook` piu'
`threading.excepthook`, il traceback in `%APPDATA%\NOVA\guasti.jsonl`, e una
finestra che lo dice quando c'e'. Il traceback non sparisce, cambia posto: va
dove serve a chi ripara.

**Non si vedeva nei test perche' i test una console ce l'hanno.** E' una
categoria di guasto da tenere a mente: quello che si manifesta solo nella
configurazione in cui il programma vive davvero.

### Quale dei quattro motivi (`spiega_http`, `LimiteUso`)

Modello spento, chiave rifiutata, credito finito, quota esaurita: quattro
notizie con quattro cure diverse, che arrivavano all'utente tutte uguali —
il JSON del fornitore dentro la bolla della chat.

**Due cose trovate, nessuna delle due cercata.**

La **chiave API finiva sullo schermo**. Il fornitore la rimanda indietro
dentro il proprio messaggio d'errore (`Incorrect API key provided: sk-...`),
e quel messaggio andava dritto in chat e nel registro. Ora `senza_chiavi()`
la copre prima che qualcuno la legga.

Il **ripiego sulla quota non e' mai partito** per le API. Il README lo
prometteva e il codice c'era, ma il riconoscimento del «riprova piu' tardi»
stava solo dentro `claude_cli`: un gradino a consumo che finiva la quota
sollevava un `RuntimeError` qualunque, che il router non riconosceva. Niente
pausa, niente ripiego, mai. Una funzione documentata che non era mai stata
esercitata.

### Il verificatore (`nova/harness_prova.py`)

Si applica una modifica al codice solo se i test non peggiorano. Il confronto
e' con **prima**, non con il verde assoluto: su un progetto vero qualche
prova rossa c'e' quasi sempre, e un verificatore che pretende il verde non si
accende mai (e' D18, gia' scritta per il banco, e vale identica qui).

**Il buco vero era piu' vecchio.** `applica()` conosceva quattro estensioni —
`.md .txt .html .htm`. L'harness apriva, colorava e commentava trentadue
estensioni di codice, sapeva proporre una modifica a un `.py`, e **non sapeva
applicarla**. Lo diceva solo al momento del bottone. Il verificatore sarebbe
stato inutile senza accorgersene: si scrive il controllore e si scopre che
non c'era niente da controllare.

### L'attesa che si vede passare (`nova/attesa.py`)

«Sto pensando...» fermo per trenta secondi non e' informazione: e' un
programma che sembra rotto, e la reazione non e' aspettare, e' chiudere la
finestra — cioe' buttare via il lavoro mentre stava per finire.

Il battito ripete lo stato con i secondi che passano. Non e' una barra di
avanzamento e non finge di esserlo: NOVA non sa quanto manca, e una barra che
si inventa una percentuale mente. Da quanto sta andando lo sa, e quello e'
vero.

**Il seguito, il giorno stesso:** tutto quel lavoro non arrivava a nessuno.
In `--ask` — che e' esattamente come il guscio interroga NOVA — `on_status`
era `lambda s: None`. Lo stato veniva calcolato a ogni passo e buttato. Si e'
aperto un canale vero: Python lo scrive marcato su stderr, `cervello.rs` lo
legge **riga per riga mentre scorre** (prima leggeva tutto alla fine con
`wait_with_output`: uno stato che arriva alla fine non e' uno stato, e' un
ricordo), e stdout se lo legge un filo suo — leggere un tubo per volta
significa riempire l'altro e restare li'.

### La conferma dice cosa fa (`preview`)

Cinquantacinque tool su sessanta la frase ce l'avevano. I cinque mancanti
sono elenchi, quindi non chiedono conferma e il buco non si era mai visto —
ma da quando la stessa frase e' anche lo stato, `automazioni_elenco({})` sullo
schermo dice a chi guarda solo che sta guardando dentro un programma.

Sistemato anche il ripiego, che e' quello che vedra' il tool scritto fra sei
mesi da chi si dimentica la `preview`.

### Il registro si cerca (`registro.cerca`, `--registro`)

La promessa e' «cio' che non si annulla, si annota». La meta' scritta c'era;
quella letta no. La domanda vera non arriva il primo giorno: arriva tre
settimane dopo, ed e' sempre della stessa forma — una parola che ci si
ricorda, e un periodo vago. Senza risposta, la responsabilita' resta teorica.

**Trovato provandolo sulla macchina vera:** dove c'era `— oggi —` si leggeva
`? oggi ?`. La console di Windows e' in tabella codici 850 e il trattino
lungo non ce l'ha. Non e' un guasto, ma da fuori sembra esattamente un
guasto, ed e' la prima riga che uno legge. Provare i comandi su un terminale
vero e' un controllo che nessun test sostituisce.

### «Dove sono i miei dati?» (`nova/dati.py`, `--dati`)

E' la domanda che decide se qualcuno lascia installato un programma che gli
legge la posta e gli tiene le password. Stava sparsa in dodici moduli e nel
README a parole: «vivono in `%APPDATA%\NOVA`», che e' vero e non e' una
risposta.

Quattro colonne, e la quarta e' quella che nessuno scrive mai: **cosa succede
se lo cancelli**. E' la sola che permetta di fare pulizia senza paura.

### Cosa esce dal PC, nel pannello

Il momento in cui uno decide se un cervello va bene e' quello in cui lo
clicca, non quello in cui legge il README.

«In casa» si decide dall'**indirizzo**, non dal nome del fornitore: Ollama e
LM Studio parlano lo stesso dialetto delle API remote ma girano qui. Darli
per remoti sarebbe un allarme falso, e gli allarmi falsi insegnano a non
leggere gli allarmi.

**Provato con Chromium su sette configurazioni**, e da li' e' uscita la frase
«A Altro endpoint compatibile OpenAI arrivano...», che non si puo' leggere.

### Di interfacce ce n'era una di troppo

Si e' vista perche' il collegamento sul Desktop di questa macchina puntava
ancora a `pythonw run_nova.pyw`, che apriva la vecchia finestra PyQt. Il
collegamento era vecchio, **ma la porta era aperta davvero**: ci passava
chiunque facesse doppio clic o lanciasse `python -m nova`.

Due interfacce non sono una scelta in piu' per l'utente, sono due posti dove
le cose si scollano: i menu del cervello stavano solo in una, la fascia sulla
riservatezza pure, e alla domanda «cosa vede uno appena installato» le
risposte erano due — il che vuol dire che a quella domanda non si rispondeva.
Tolte 746 righe.

### I primi cinque minuti

Finita l'installazione uno vede un orb, e sa che NOVA «puo' fare cose sul
PC», che e' un modo di non dire niente. La prima domanda non e' «come
funziona» ma **«cosa le chiedo»**.

Tre prove che si mandano con un clic, scelte per essere vere: nessuna tocca
un file dell'utente, tutte finiscono in fretta, ognuna mostra qualcosa che
una chat non sa fare. La terza si verifica il giorno dopo, ed e' l'unica
prova che una memoria esiste davvero.

Scrivendo il test si e' corretta una frase gia' scritta: «nessuna delle tre
cambia niente» era falso, la terza un nodo in memoria lo scrive. Adesso dice
quello che e'.

**Trovato per caso, e vale piu' della sezione:** la prova sul guscio
guardava **una pagina sola**. Controllava che `impostazioni.html` non fosse
piu' recente del binario, mentre si era appena cambiata `index.html` — che
sarebbe rimasta fuori dal guscio senza che nessuno lo dicesse. Ora guarda
tutta la cartella `ui/`.

### Disinstallare

Un disinstallatore e' l'ultima cosa che un utente ricorda di un programma, e
quello che si ricorda e' se ha lasciato in giro roba.

La cosa che pesava di piu' non era nell'elenco: le **attivita' pianificate**,
l'unica che *continua a girare* dopo la disinstallazione. Ogni cinque minuti
Windows prova ad avviare un programma che non c'e' piu'. Un file dimenticato
e' disordine; un'attivita' dimenticata e' un guasto che si presenta da solo
settimane dopo, a chi non ha piu' modo di capire da dove arriva.

Il filtro guarda l'inizio del nome e non «contiene NOVA»: con «contiene» si
cancellerebbe l'attivita' di qualcun altro chiamata «Innovation backup», e il
danno non si scopre finche' non serviva. Provato con quella come esca.

**Errore da registrare.** Per provare il giro vero e' stato copiato
`install.ps1` in una cartella temporanea e lanciato da li' con
`-Disinstalla`. Lo script agisce sul **sistema**, non sulla cartella da cui
parte: ha fermato tre processi, tolto l'avvio automatico e il collegamento
sul Desktop di una macchina in uso. Rimesso tutto entro un minuto. La
lezione, che vale oltre l'episodio: **il test si scrive prima**. Fosse
esistito, il caso «provalo senza farlo davvero» ci sarebbe gia' stato, e non
sarebbe servito provarlo a mano.

### Il pannello in tre fasce

Otto schede tutte uguali in una griglia sola: per trovarne una bisognava
leggere tutti e otto i titoli. E con `auto-fit` l'ordine cambiava con la
larghezza della finestra — quindi non si imparava mai dove sta una cosa, e
sapere a memoria dove stanno i comandi e' meta' del motivo per cui un
pannello sembra ordinato.

Tre fasce con un titolo e una riga di spiegazione: **chi ragiona** (cambia
cosa NOVA sa fare), **come ti parla** (come si presenta), **com'e' messa**
(non si tocca quasi mai, si guarda quando qualcosa non va). Tre domande
invece di otto voci.

L'altra meta' del disordine erano le altezze. Quattro schede sono sezioni e
non caselle — il cervello porta dentro un modulo intero, la voce ha sei campi
e due prove, la memoria tre interruttori, l'autonomia un selettore a tre —
e in colonna accanto a una scheda da tre righe lasciavano un buco alto mezzo
schermo. Vanno a riga intera, dopo le corte.

**Guardarlo e' servito piu' che pensarlo.** Ogni passaggio e' stato reso in
Chromium e guardato: il primo assetto lasciava Autonomia sola in una colonna
con un buco accanto, il secondo metteva Voce fra due schede corte con un
vuoto di ottocento pixel, e un terzo tentativo ha **rotto l'HTML** — la
scheda Memoria e' finita disegnata dentro quella Stato, perche' tagliare un
file per indice di stringa non rispetta i confini dei tag. Rifatto
ricostruendo il corpo dai pezzi interi. Le tre volte il difetto era evidente
in un'occhiata e invisibile a qualunque prova testuale.


---

## 30 agosto 2026, sera — il cantiere Rust, primo colpo

`core/crates/nova-ricette`: il riconoscimento delle procedure, portato dal
Python al Rust. Scelto per quello che **non** ha — nessuna finestra, nessuna
chiamata a Windows, nessuna rete, nessuna dipendenza — e perche' una prova
c'era gia'. Serve a rispondere con un numero invece che con una stima alla
domanda «quanto costa portare il resto».

### Il porting non e' un'occasione per migliorare

Soglie, pesi e guardie sono quelli del Python fino all'ultima cifra, comprese
le stranezze che sembrano sbagliate e non lo sono: la rarita' senza
logaritmo, il contenimento asimmetrico, i bordi `«»` sui trigrammi, la
guardia sulla lettera iniziale. Cambiare qualcosa mentre si traduce vorrebbe
dire non sapere piu' se una differenza fra le due versioni e' un errore di
traduzione o un miglioramento voluto — ed e' il modo in cui un porting
diventa una riscrittura che nessuno sa piu' confrontare.

### Il banco di confronto

Un porting che «sembra giusto» non e' un porting. Il Python scrive archivio e
domande su stdin, il binario Rust risponde con i propri punteggi su stdout, e
si confronta cifra per cifra. Sedici domande scelte per toccare i casi che
hanno insegnato le guardie: refusi (`inobx`), sinonimi (`email`/`mail`),
parole che non c'entrano, domanda vuota, sole parole vuote, accenti e
punteggiatura, e le due trappole storiche — `ricetta`/`letta` e
`stazione`/`situazione`.

**Sedici su sedici d'accordo, al primo colpo utile.** L'unico scostamento
trovato e' stato nel banco stesso, non nelle due implementazioni.

### I numeri, che erano il punto

| | |
|---|---|
| Python: nucleo del riconoscimento | 143 righe |
| Rust: la stessa cosa, piu' i commenti | 285 righe |
| Banco di confronto | 92 righe |
| Prove Rust proprie | 4 |
| Velocita' su 28 procedure vere | 1,92 ms → sotto 0,5 ms a domanda |

**Circa due righe di Rust per riga di Python**, commenti compresi — e i
commenti qui sono meta' del file, perche' spiegano perche' una soglia e'
quella. Il risparmio di tempo, un millisezzo e mezzo per turno, conferma
quello che il banco diceva gia': **non e' un progetto di velocita'.**

Una cosa che si e' vista solo scrivendo: `unicodedata.normalize("NFKD", ...)`
in Python e' una riga, in Rust vorrebbe dire portarsi dietro le tabelle
Unicode. Qui non serve — subito dopo si tiene solo `[a-z0-9]` e il resto cade
comunque — quindi bastano le lettere accentate che compaiono davvero. Ma e'
il tipo di riga che in Python non si nota e in Rust va decisa, ed e' li' che
il conto «due righe per una» viene fuori.


### Secondo colpo: il BM25, e la scoperta che era il pezzo sbagliato

`core/crates/nova-memoria`: BM25, tokenizzazione, fusione RRF e coseno. Stesso
metodo, stesso banco — trentacinque confronti, tutti d'accordo al primo colpo,
compresi i casi che mordono: accenti, domanda vuota, sole parole ferme, un
documento lunghissimo (dove conta la normalizzazione sulla lunghezza) e due
ranking a pari merito.

Manca l'embedder locale, e non per dimenticanza: assegna i secchielli con
MD5, e riprodurre gli **stessi** secchielli vorrebbe dire portarsi dietro
un'implementazione di MD5. La meta' sparsa e' quella che pesa di piu' —
l'embedder predefinito e' a hash e non sa che «guarda se ho posta» e
«controlla le mail» sono la stessa cosa.

**Poi si e' misurato, ed e' venuto fuori l'errore.**

| pezzo | costo |
|---|---|
| `bm25.cerca` | **0,004 ms** |
| `embedder.embed` (la domanda) | 0,024 ms |
| `reindicizza` | 0,35 ms |
| `cerca` per intero | **26,5 ms** |

Il BM25 costa quattro **microsecondi**. Ne avevo portato in Rust un pezzo che
non era mai stato lento, sulla base della stessa parola — «memoria a grafo,
25 ms» — che avevo misurato al mattino senza andare piu' a fondo.

I ventidue millisecondi mancanti stanno in `Vault.refresh_if_changed()`, che
`cerca` chiama per prima cosa: fa lo `stat` di tutti e centotrentasei i file
del vault, **a ogni messaggio**. Non e' calcolo, e' disco — e in Rust sarebbe
stato piu' veloce, ma sarebbe rimasto sbagliato.

La cura e' una riga di attesa: al massimo una rilettura ogni due secondi, con
un `forza` per chi ha appena scritto e vuole rileggere. **Da 25,7 ms a 3,2
ms**, e una nota corretta in Obsidian si vede lo stesso — «subito» ed «entro
due secondi» sono la stessa cosa per una persona, mentre rileggere a ogni
frase e rileggere ogni due secondi non lo sono affatto.

Il costo Python per turno misurato stamattina era ventotto millisecondi. Ne
restano **sei**, e non per il Rust: per una riga di Python.

### Una cosa che il porting ha fatto vedere

Nell'elenco delle parole ferme della memoria c'e' `e'` con l'apostrofo, e non
c'e' `è`. Sono due stringhe diverse, quindi chi scrive con l'accento si porta
in memoria un termine che non distingue niente. Non e' un errore di
traduzione — il Python fa lo stesso, e il banco infatti concorda — ma e' il
genere di cosa che si vede solo riscrivendo una riga che si e' sempre letta.


### Il prefisso, l'avvio, e una ricerca web che mentiva

**Il prefisso.** La cosa che vale di piu' in tutto il costo di un turno e non
si vede: diecimilatrecento token di regole e schemi che llama.cpp non
rielabora, perche' non cambiano. E' gia' scritto giusto — contesto e ricette
stanno in coda alla domanda — ma e' esattamente il genere di cosa che
qualcuno rimette «nel posto giusto» fra sei mesi. Non si romperebbe niente:
si diventerebbe dieci volte piu' lenti in silenzio. Adesso c'e' una prova,
che confronta due prompt costruiti a ora ferma e pretende che siano identici
carattere per carattere.

Scrivendola e' venuta fuori una prova instabile scritta da me: il primo
tentativo confrontava due prompt a un secondo di distanza, e l'ora dentro il
prompt e' al minuto — sarebbe passata cinquantaquattro volte su
cinquantacinque. Una prova che fallisce ogni tanto non e' una prova, e' una
che si impara a ignorare.

**L'avvio.** `import nova.tools` costava 163 ms, e 115 erano `requests`:
due terzi del tempo di accensione per una libreria che serve solo a chi cerca
sul web. Importata dentro la funzione invece che in cima al modulo, sono 94
ms. Non e' una cifra enorme, ma le importazioni pesanti si accumulano una
alla volta senza che nessuno decida mai di rallentare l'avvio, e ora c'e' una
prova che le tiene fuori.

**E poi la cosa vera.** Provando che la rete funzionasse ancora dopo il
cambio: `web_search` tornava «nessun risultato o motore di ricerca non
raggiungibile». Non l'avevo rotto io — i due raschiatori leggono l'HTML di
DuckDuckGo con delle espressioni regolari, e quell'HTML e' cambiato.

Il difetto pero' non e' che siano scaduti: e' che **non sollevavano niente**.
Trovavano zero risultati, e da zero risultati NOVA concludeva «non
raggiungibile» — che era falso. Il motore rispondeva benissimo, era il
lettore a non capirlo piu'. Un tool che mente sul motivo del proprio
fallimento manda chi lo usa a cercare il guasto dalla parte sbagliata: si
controlla la rete, il proxy, il firewall, e il guasto e' in una riga di
espressione regolare.

E c'erano **due ricerche web**, come c'erano due chat: `nova/cerca.py`, che
guida un Chrome vero in una porta e un profilo suoi e funziona benissimo, e
questa, che era morta. Ora `web_search` prova prima con il browser — che non
si rompe quando cambia una classe CSS — e tiene i raschiatori come ripiego.
Quando non trova niente dice cosa ha provato e come e' andata, invece di
inventarsi una diagnosi.


### La suite provata dove non c'e' niente

Otto file di prova nuovi in una giornata, tutti scritti e verificati sulla
macchina di sviluppo. Provati **in un ambiente nudo** — Linux, senza Chrome,
senza le librerie dei documenti, senza i binari Rust — sei fallivano.

Quattro erano miei, e tutti dello stesso tipo: **fallire invece di
dichiararsi non provabili**. La convenzione di NOVA e' che l'uscita 2
significhi «qui non si puo' provare», e la CI la tratta come «saltata»
invece che come rossa. Le due prove dei banchi Rust cercavano il binario
guardando se il file c'e': su un Linux che monta la cartella di Windows il
`.exe` si vede benissimo e non si esegue, quindi morivano con «Exec format
error». Le altre due morivano su un `import` mancante.

E' la stessa forma della lista compatibilita', vista da dentro: **una prova
che gira su una macchina sola non e' una prova, e' un promemoria.** Adesso
in un ambiente nudo la suite fa 34 verdi e 6 saltate, e le due che restano
rosse lo sono perche' quella VM non puo' cancellare un file — cosa che sulla
macchina vera e sulla CI non succede.

Vale la pena notare quando e' successo: dopo aver chiuso l'intera lista
sull'attrito cognitivo e portato due pezzi in Rust, cioe' quando sembrava
tutto a posto. Bastava eseguire la stessa suite altrove.


### Il modello acceso, e i primi numeri veri della giornata

Fin qui tutte le misure erano sui pezzi che girano *senza* il modello, e
dicevano millisecondi. Acceso llama-server e mandato il prompt che NOVA manda
davvero — 12.492 token — sono venuti fuori i numeri che contano.

**Il primo non e' una velocita', e' un divario.**

| | prompt |
|---|---|
| primo messaggio di una conversazione | **25,8 s** |
| tutti quelli dopo | **1,5 s** |

Diciassette volte. E' la cache del prefisso che lavora, e adesso c'e' un
numero sotto la frase «quella scelta vale piu' di qualunque riscrittura»
scritta stamattina. Chi spostasse memoria e ricette nel messaggio di sistema
pagherebbe venticinque secondi a messaggio, in silenzio.

Spiega anche una cosa che avevo attribuito altrove: i «trenta secondi che
sembrano rotti» di ATT-4 sono **questo**. Non e' il modello lento, e' il primo
prompt di una conversazione. Il battito che ho costruito stamattina serve
esattamente li'.

**I flag, misurati uno alla volta.**

| configurazione | layer | prompt a caldo | generazione |
|---|---|---|---|
| come prima | 53 | 1504 ms | 6,0 t/s |
| `-fa on` | 53 | 1541 ms | 6,1 t/s |
| KV a 8 bit | 53 | 1281 ms | 6,5 t/s |
| KV a 8 bit, 60 layer | 60 | **691 ms** | **9,0 t/s** |
| KV a 8 bit, 62 layer | 62 | 600 ms | 7,7 t/s |
| KV a 8 bit, 64 layer | 64 | — | satura, crolla |

**Flash attention era gia' acceso.** Il valore di fabbrica in questa build e'
`auto`, e auto vuol dire on: metterlo a mano sarebbe stata una riga di
changelog per un guadagno che non esiste. Era il punto 2 della lista, e la
lista lo dava per acquisito.

**E la KV a 8 bit non serve a calcolare piu' in fretta.** A parita' di layer
vale un otto per cento. Serve a occupare meta' memoria, e quella meta'
diventa layer che tornano sulla GPU: da 53 a 60 sono **piu' cinquanta per
cento di generazione e meno cinquantaquattro di prompt**. Il guadagno non e'
nel flag, e' in cosa il flag permette.

A 62 layer la generazione **peggiora** pur avendo il prompt piu' veloce, e a
64 la VRAM satura e crolla. E' la curva che il README descriveva a parole
(«il driver ripiega in silenzio sulla memoria condivisa») vista per la prima
volta con dei numeri sopra.

**Cosa si e' cambiato, e cosa no.** NOVA usa la KV a 8 bit di suo, e la stima
dei layer sa che la cache e' piu' piccola: 53 diventano 55. Non 60. Sbagliare
per eccesso non da' un errore — da' un modello che parte e va dieci volte piu'
piano senza dirlo — e una stima che indovina sulla macchina di chi la scrive
e sbaglia altrove e' esattamente il difetto che questa lista vuole togliere. I
60 stanno nel README, misurati, per chi li vuole a mano.

**Un errore per strada, che vale la pena scrivere.** Il primo banco lanciava
llama-server con `-ngl 999`, cioe' «tutto sulla GPU». E' il caso patologico
che NOVA evita apposta: la VRAM satura, il driver ripiega sulla RAM condivisa
e tutto rallenta di dieci volte. Ci sono voluti cinque minuti a 99% di GPU per
capire che stavo misurando un regime in cui **nessun confronto fra flag dice
niente**, perche' il collo di bottiglia e' un altro e resta lo stesso qualunque
cosa si cambi.


### Terzo colpo: il registro

`core/crates/nova-registro`: cercare, riassumere e raccontare le azioni che
non si annullano. I primi due pezzi erano aritmetica; questo e' il primo che
tocca la promessa su cui NOVA sta in piedi. Se le ricette divergono si sbaglia
un ordinamento; se diverge questo, una candidatura non si ritrova piu' — e una
responsabilita' che non si puo' esercitare non e' una responsabilita'.

Ventisette confronti: parole senza accenti e senza maiuscole, piu' parole in
qualunque ordine, filtri per tipo, per esito e per data, il taglio a N, il
racconto raggruppato per giorno, il riassunto.

Due cose che il porting ha costretto a decidere, e che in Python erano
implicite:

**«Ieri» e' aritmetica civile, non una libreria.** In Python `timedelta` lo
regala; in Rust senza dipendenze bisogna scriverlo, e scrivendolo si e'
dovuto decidere cosa succede il primo del mese, il primo dell'anno e il 29
febbraio. Le prove ci sono, compreso il 1900 — che non era bisestile, perche'
la regola gregoriana non e' «divisibile per quattro».

**A pari merito serve un secondo criterio.** Il riassunto ordina i tipi dal
piu' frequente, e con due tipi a pari merito una tabella hash li tira fuori
in ordine diverso a ogni esecuzione. In Python non si era mai visto perche'
i dizionari mantengono l'ordine di inserimento; in Rust si vede subito. Ora
a parita' si ordina per nome, in tutte e due le versioni.

**E il banco ha trovato un errore mio, non del codice.** Il confronto sul
filtro per data falliva: il Python «trovava» righe di tre settimane prima. La
`leggi` finta che gli avevo messo davanti ignorava la finestra temporale e
faceva passare tutto — quindi la prova non provava quel filtro, e la
differenza sembrava un difetto del Rust. E' il rischio di ogni banco di
confronto: se il finto non si comporta come il vero, si confrontano due cose
che non sono quelle.


### Quarto colpo: i modelli, e la circolarita' ammessa in un commento

Il quarto pezzo portato e' `nova-modelli`: trovare i GGUF sul disco, leggerne
la forma, calcolare quanti strati stanno in VRAM. E' quello con la ragione
piu' forte per stare in Rust, e la ragione non e' la velocita' — sta scritta
in testa al modulo Python, da mesi, senza che nessuno l'avesse letta come un
problema:

> Modulo di sola libreria standard, di proposito: viene eseguito
> dall'installatore prima che le dipendenze del progetto siano garantite.

E' una circolarita' ammessa in una riga di commento. Per decidere quale
modello serve a questa macchina bisogna gia' avere Python installato — cioe'
il primo passo dell'installazione dipende da qualcosa che l'installazione non
ha ancora fatto. Il commento la rende accettabile chiamandola disciplina
(«solo libreria standard»); e' una toppa ben messa su un buco che resta. Un
binario che cerca, legge e calcola su una macchina appena accesa la scioglie e
basta.

Vale la pena notare che nessuna delle tre liste conteneva questa voce. Non e'
ottimizzazione, non e' compatibilita' in senso stretto, non e' attrito
cognitivo: e' un vincolo di ordine che si vede solo guardando **quando** una
cosa deve funzionare, non cosa fa.

**Le radici si passano da fuori.** La versione Python sa cos'e' un disco
fisso: chiama `GetDriveTypeW` dentro il modulo della ricerca. Quella Rust no —
riceve un elenco di cartelle e percorre quelle. La riga che parla a Windows e'
finita in `nova-platform`, accanto a «quali schermi ci sono», che e' una
domanda della stessa famiglia. Non e' pignoleria di architettura: e' cio' che
ha permesso di provare la ricerca su una cartella finta, costruita apposta con
i casi che contano — il file rinominato, lo scaricamento a meta', il
proiettore accanto al modello, la stessa copia in due posti — invece di
provarla sui sei modelli veri che ci sono su questo PC, che dimostrerebbero
solo che i due codici sono d'accordo *qui*.

**Il vocabolario si conta e non si tiene.** In un GGUF moderno
`tokenizer.ggml.tokens` e' un vettore da centocinquantamila stringhe, e serve
a nessuno dei due lettori: si legge la lunghezza e si salta. Il lettore Python
lo materializzava e poi lo sostituiva con la scritta `<array len=N>` — allocava
decine di megabyte per buttarli. In Rust si scavalca con una `seek`. E' l'unico
punto del porting dove la velocita' e' un argomento vero, ed e' un dettaglio.

**E non si crede all'intestazione sui numeri.** Un file troncato a meta'
scaricamento dichiara volentieri quattro miliardi di chiavi. Se ci si crede,
si prova a fare spazio per quattro miliardi di voci e il processo muore per
esaurimento di memoria invece di dire «questo file e' incompleto». Ci sono tre
tetti — chiavi, stringhe, vettori — e sono li' per quello. La cartella degli
scaricamenti di chi sta installando NOVA e' esattamente il posto dove i file a
meta' si trovano.

### Le tre prove che sono fallite, e perche' era colpa della prova

Il banco e' partito con tre righe rosse su trentadue, e nessuna delle tre era
un difetto del codice.

La prima: `trova(extra=[...])` in Python **aggiunge** le cartelle indicate a
quelle note, e non esiste un modo di dire «guarda solo qui». Il lato Python
percorreva anche i sei modelli veri di LM Studio mentre il lato Rust vedeva
solo la cartella finta — due elenchi che non potevano coincidere. In Rust le
radici sono un dato che si passa; in Python sono cablate dentro la funzione.
La prova le zittisce, ma l'asimmetria resta da sanare, ed e' la stessa
riflessione di D36 vista da dietro.

Le altre due erano aritmetica mia: la soglia era sotto il file che doveva
scartare, e il conteggio atteso era quello di prima di averla alzata. La
lezione e' la stessa dell'errore col filtro delle date del terzo colpo, e a
questo punto si e' ripetuta abbastanza da essere una regola: **quando il banco
dice che il Rust sbaglia, il primo sospettato e' il banco.** Su quattro pezzi
portati, tutte le divergenze trovate finora sono state mie, nessuna del
codice — il che dice qualcosa di buono sul metodo (i due lati vengono davvero
confrontati cifra per cifra) e qualcosa di scomodo su chi scrive le prove.

### E poi il difetto vero, trovato guardando due file che scaricavano

Il pezzo era finito, provato e depositato. Poi, per curiosita', si e' chiesto
al binario appena costruito cosa pensasse dei due Gemma in corso di
scaricamento sul disco. Ha risposto **«va bene»** su entrambi.

Non e' un difetto del porting: e' un difetto di NOVA, vecchio quanto il
modulo, copiato fedelmente in Rust perche' il metodo dice di copiare fedelmente.
In tre punti - il commento di `_e_gguf`, il messaggio di `verifica_file` e la
documentazione - c'era scritto che i primi quattro byte riconoscono «uno
scaricamento interrotto». E' falso, e per capirlo bastava guardare dove sta
l'intestazione: **all'inizio del file**. Un modello fermo al sessanta per
cento ce l'ha tutta, ed e' indistinguibile da uno sano fino al momento in cui
llama.cpp prova a caricarlo e muore su qualcosa che non si legge. E' di nuovo
la forma di D28 vista da lontano: il guasto non e' che manca il controllo, e'
che il controllo c'era, aveva un nome che prometteva piu' di quello che
faceva, e nessuno l'aveva messo alla prova su un file a meta'.

La cartella degli scaricamenti di chi installa NOVA e' esattamente il posto
dove i file a meta' si trovano.

**Il controllo vero.** La tabella dei tensori dice dove comincia l'ultimo, e
il file deve arrivarci. Non si calcola quanto pesa ogni tensore: vorrebbe dire
tenere aggiornata la tabella dei tipi di ggml, che cambia fra una versione e
l'altra di llama.cpp, e sbagliarla vorrebbe dire dichiarare rotto un modello
sano. Meglio un controllo che non prende il file tagliato dentro l'ultimo
tensore che uno che ogni tanto accusa un modello innocente: qui i falsi
allarmi sono il danno peggiore.

Sui quattro file veri di questa macchina:

| file | ha | gli servono | verdetto |
|---|---|---|---|
| `gemma-4-26B-A4B-it-UD-Q3_K_XL` | 12,02 GB | 12,02 GB | intero |
| `Qwen3.8-27B-Q4_K_M` | 15,66 GB | 15,66 GB | intero |
| `gemma-4-26B-A4B-it-UD-IQ3_XXS` (in corso) | 7,17 GB | 10,63 GB | mancano 3.545 MB |
| `gemma-4-26B-A4B-it-UD-IQ4_NL` (in corso) | 9,57 GB | 12,68 GB | mancano 3.189 MB |

Nessun falso allarme sui due sani, e sui due a meta' un messaggio che dice
**quanto** manca invece di limitarsi a dire di no. La correzione e' andata in
tutti e due i lati - Rust e Python - perche' il Python e' quello che gira
oggi, e un difetto conosciuto lasciato in piedi «tanto poi lo togliamo» e' un
difetto in produzione.

E c'e' un piccolo regalo in coda: per contare i tensori bisogna attraversare i
metadati, e il lettore Python li attraversava **materializzando** il
vocabolario - centocinquantamila stringhe allocate e subito buttate, per ogni
file candidato. Ora salta, come fa il Rust. Non era il motivo per cui si
guardava li'.

### Il metodo, alla quarta ripetizione

Vale la pena fermarsi su una cosa. Il difetto non e' uscito da una lista, da
una prova, o dal porting in se'. E' uscito perche' avendo in mano uno
strumento nuovo lo si e' puntato su dei dati veri che si avevano sottomano —
due file che stavano scaricando. Tre righe di comando, nessuna aspettativa
particolare.

E' la stessa forma delle altre volte: la chiave nel messaggio d'errore,
l'orb che non riceveva lo stato, il ripiego mai partito. **I difetti peggiori
si trovano guardando qualcosa di vero mentre si stava facendo altro.** La
differenza, stavolta, e' che lo strumento con cui guardare l'avevamo appena
finito di costruire.

### I due modelli, uno dopo l'altro, e una previsione che si e' avverata

Con la GPU libera e il banco in mano, la misura che mancava: gli stessi
dodicimila token di prompt, la stessa configurazione, i due modelli uno dopo
l'altro nella stessa sessione — non due giornate diverse, che sarebbero due
misure diverse.

| | strati in GPU | freddo | caldo | generazione |
|---|---|---|---|---|
| Qwen3.8 27B Q4_K_M (15,7 GB) | 53 su 65 | 26,5 s | 1.363 ms | 6,0 tok/s |
| Gemma 4 26B-A4B Q3_K_XL (12,0 GB) | 30 su 30 | 6,1 s | 145 ms | 42,4 tok/s |

Sette volte in generazione, nove sul prompt a caldo. Il README lo aveva
previsto in prosa mesi fa — «non si guadagna una frazione, si cambia
categoria» — e adesso al posto della frase c'e' una tabella.

**Ma la lettura giusta non e' «i MoE sono veloci».** La colonna che spiega
tutte le altre e' la prima: 30 su 30 contro 53 su 65. E' la stessa curva che
il banco aveva gia' trovato girando intorno al limite della scheda — da 53 a
60 strati la generazione cresce del cinquanta per cento, a 64 crolla. Qui
non si sta girando intorno al ginocchio: uno dei due modelli sta tutto dentro
e l'altro no, e i dodici strati che Qwen lascia in RAM costano piu' di tutto
il resto messo insieme. Il MoE non fa la magia: rende possibile il «ci sta».
Tremilaottocento milioni di parametri attivi invece di ventisette miliardi
sono cio' che permette a un modello da 26B di stare in dodici gigabyte senza
diventare inservibile.

E' anche la difesa di `estimate_gpu_layers`, l'aritmetica portata in Rust
poche ore prima. Il primo banco della giornata era partito con `-ngl 999`,
cioe' «mettine quanti ne entrano, che ci pensa il driver»: e' il regime in cui
nessun confronto significa niente, perche' il driver ripiega in silenzio sulla
memoria condivisa e ogni configurazione misura la stessa lentezza. Qui i 53 e
i 30 non sono scelte del driver: sono conti fatti prima, ed e' per questo che
la tabella si puo' leggere.

**Due cose che questa misura non dice.** Le quantizzazioni non sono pari —
Q3_K_XL contro Q4_K_M — e non e' una svista: la regola del catalogo e'
scegliere la piu' grande che *entra*, quindi la disparita' e' esattamente la
scelta che si stava misurando. E si e' misurata la velocita', non la qualita'
delle risposte, che con un cronometro non si misura. Il compromesso che il
README dichiara resta in piedi: su un ragionamento difficile il denso e'
ancora avanti.

Resta una domanda che non e' tecnica e non decido io: `models.json` dice
`consigliata: true` su Qwen3.8 27B, e su una scheda da 16 GB quel consiglio
ora ha contro una tabella.

### La memoria video, e la scheda che prometteva quello che non aveva

CMP-6 era l'unica voce della lista compatibilita' che non aspettava un secondo
PC, ed era anche la piu' antipatica: la stima della VRAM chiamava
`nvidia-smi`. E' il programma di NVIDIA. Su una Radeon o su una Arc non
esiste, il comando fallisce, la stima torna zero, e zero vuol dire «tutto in
CPU». Chi aveva una scheda AMD non la usava e non gli veniva detto — il
fallimento silenzioso piu' vecchio rimasto in casa, per giunta dentro il
modulo che tutto il resto del codice serve a evitare.

DXGI risponde alla stessa domanda per qualunque scheda sappia disegnare su
Windows, senza avviare un processo: microsecondi invece dei quindici secondi
di tetto che `nvidia-smi` si portava dietro. Dietro `nova-platform`, come i
dischi, con la stessa forma: un `mod imp` per Windows e uno che dice
onestamente che macOS e Linux non ci sono ancora.

**Poi la prova ha trovato una cosa che non cercavo.** L'assertiva era la piu'
banale che si possa scrivere — «il libero non puo' superare il totale» — ed e'
diventata rossa:

    AMD Radeon(TM) Graphics: liberi 15643 su 485 totali

Su questa macchina ci sono **due** schede: la GeForce e la Radeon integrata
del processore. L'integrata ha 485 MiB suoi e dichiara quindici gigabyte
disponibili, perche' il «budget» di DXGI comprende la memoria di sistema che
puo' farsi prestare. Il numero e' vero. E' RAM.

Il pericolo non e' teorico: se `scheda_principale` avesse scelto per memoria
*libera* invece che per memoria *dedicata*, l'integrata avrebbe vinto sempre,
e NOVA avrebbe caricato dodici gigabyte di modello «sulla GPU» ritrovandoseli
in RAM. Sarebbe stato il rallentamento da dieci volte con l'aria del successo
— la stessa cosa che stavamo togliendo, rimessa dentro dalla porta di
servizio, in nome della compatibilita'. Ora il libero e' tagliato al dedicato,
e la scelta si fa sulla memoria propria.

**E DXGI e' piu' ottimista di `nvidia-smi`**, che e' la direzione sbagliata in
cui sbagliare. Misurato qui: 15.341 contro 14.793 MiB, scarto +548. Non
misurano la stessa cosa — `memory.free` e' quanto e' libero adesso in
assoluto, il budget e' quanto il sistema e' disposto a darci contando che puo'
sfrattare chi non sta usando la sua — quindi non devono coincidere, ma lo
scarto deve stare dentro il margine. Ci sta: 548 contro 900 MiB di riserva
piu' il 4%. E' la prima volta che quella riserva ha un numero che la
giustifica invece di essere una cifra prudente scritta a occhio. In pratica la
stima passa da 53 a 56 layer, e la curva misurata stamattina dice che il
massimo e' a 60 e il crollo a 64: ci si avvicina all'ottimo restando dalla
parte giusta.

**E il tiro al buio, che era rimasto aperto e adesso non c'e' piu'.** Quando
la VRAM non si leggeva, `_gpu_layer_ladder` partiva da `-ngl 64`. C'era una
scala di ripiego che scende di sei layer a ogni errore di memoria — ma la
memoria condivisa **non da' errori**: accetta tutto e va dieci volte piu'
piano, quindi la scala non scattava mai. Lo stesso difetto del GGUF a meta'
con un altro vestito: un meccanismo di sicurezza che aspetta un'eccezione da
qualcosa che non ne solleva, cioe' nessun meccanismo di sicurezza.

L'avevo lasciato aperto perche' mi sembrava una decisione di prodotto. La
risposta e' stata una riga: *«e' chiaro che debba stare su tutti i PC, quindi
il calcolo e' doveroso»* — ed e' piu' netta di come l'avevo posta io. Non e'
«zero o sessantaquattro»: e' che **un numero mancante non e' un'informazione
neutra**. Tre funzioni piu' in la' diventa un `-ngl` tirato a caso, e un
programma che deve girare su qualunque macchina non puo' permettersi un
parametro deciso dal caso proprio sulla macchina che non conosce.

Quindi il calcolo si fa sempre, e senza memoria video la risposta e' zero
strati — sul processore, lento di sicuro invece che finto veloce, e detto, con
il motivo e con come rimediare a mano.

**Ma «si va in CPU» non deve diventare la normale**, o si e' scambiato un
difetto silenzioso con un difetto rumoroso e basta. Perche' resti un caso
raro servono piu' fonti, e adesso ce ne sono quattro in scala:

1. il budget di DXGI, dove risponde;
2. la sola memoria dedicata quando il budget non risponde, meno quello che il
   desktop tiene occupato di solito;
3. `/sys/class/drm/card*/device/mem_info_vram_*` su Linux, che e' amdgpu;
4. `nvidia-smi` come ultimo ripiego, dove esiste.

E qui e' entrata una distinzione che prima non c'era: **misurata** contro
**dedotta**. Viaggia insieme al numero e cambia il margine — su una deduzione
se ne tengono novecento MiB in piu', perche' non sappiamo cosa la scheda stia
gia' usando e l'errore in eccesso e' quello che non si vede. Su questa
macchina, a parita' di dodici gigabyte dichiarati: 42 strati se misurata, 39
se dedotta. Non e' prudenza generica: e' che una stima dichiarata per quello
che e' vale piu' di una misura mancante, purche' si sappia che e' una stima.

Il pezzo Linux e' provato con un albero di cartelle finto — `card0`,
`vendor`, `mem_info_vram_total` — e la prova che ci tengo di piu' e' quella
che scarta `card0-DP-1`: in `/sys/class/drm` ci sono anche i connettori, e
contarli vorrebbe dire elencare tre volte la stessa scheda e poi sceglierne
una a caso. Non serve avere una Radeon per provare a leggerla: servono i
file. E' la stessa idea per cui la ricerca dei modelli non sa cosa sia un
disco, applicata alla scheda video.

**E due lezioni di consegna, non una.** Il binario nuovo funzionava qui e non
sarebbe mai arrivato a nessuno: la CI raccoglie tre eseguibili per nome, e il
quarto non era nell'elenco. Sarebbe stata CMP-6 risolta sulla sola macchina
dove il problema non c'era — cioe' CMP-14 in miniatura, «da me funziona»
applicato a una correzione di compatibilita'.

La seconda e' peggiore, e l'ha trovata `git status` non dicendo niente. Nel
`.gitignore` c'era `bin/` — pensato per la cartella dei binari compilati alla
radice. Senza la barra davanti, quella riga vale per **qualsiasi** cartella
che si chiami `bin` a qualunque profondita', e in un progetto Rust `src/bin/`
e' dove stanno i sorgenti degli eseguibili. Il sorgente di `nova-schede`
sarebbe rimasto sul mio disco: compilava qui, spariva dal repository, e il
prossimo che avesse clonato avrebbe trovato un `Cargo.toml` che dichiara un
binario di cui non c'e' il codice.

Tre volte in una giornata, la stessa forma: un controllo che promette piu' di
quello che fa (i quattro byte del GGUF), una scala di sicurezza che aspetta
un'eccezione da chi non ne solleva (la memoria condivisa), una regola che
copre piu' di quanto intendesse (`bin/`). Nessuna delle tre si annuncia. Sono
tutte silenzi.

### Senza scheda video, e la promessa che era vera per meta'

Togliere il tiro al buio ha avuto una conseguenza che andava guardata in
faccia: da adesso, chiunque abbia una scheda che NOVA non sa leggere finisce
sul processore. Il README prometteva che li' «funziona, piu' lento», e quella
frase non l'aveva mai cronometrata nessuno. Una funzione documentata non e'
una funzione provata — sta scritto qualche paragrafo piu' su, a proposito del
ripiego sulla quota che non era mai partito — e una **promessa** documentata
lo e' ancora meno.

Stessa macchina, stesso prompt, zero layer sulla GPU:

| in CPU pura | prompt a caldo | generazione |
|---|---|---|
| Gemma 4 26B-A4B (MoE, 3,8B attivi) | 1,3 s | 7,6 tok/s |
| Qwen3.8 27B (denso) | 5,7 s | 1,8 tok/s |

La promessa e' vera per meta', ed e' la meta' che nel README non era scritta.
Sul processore si paga per i parametri che si **accendono**, non per quelli
che esistono: fra due modelli della stessa taglia ci sono quattro volte e
mezzo. Settevirgolasei token al secondo sono piu' veloci di quanto legga una
persona, e NOVA senza scheda video si usa davvero; a uno virgola otto una
risposta di ottanta token arriva in quarantacinque secondi, e non si usa.

Il numero che mi ha sorpreso di piu' e' un altro: **il MoE in CPU (7,6) va
piu' veloce del denso sulla GPU (6,0)** di questa macchina. Un processore
senza scheda video batte una GeForce da 16 GB, se il modello e' quello
giusto. Detto cosi' sembra un paradosso, e non lo e': la GeForce stava
girando con dodici strati in RAM, quindi non era una gara fra GPU e CPU — era
una gara fra un modello che ci sta e uno che non ci sta, di nuovo.

Cambia cosa si promette. Non «un modello qualsiasi, piu' lento», ma **un MoE,
e funziona**. E cambia anche il senso della domanda aperta di stamattina su
`models.json`: il consiglio predefinito non riguarda solo chi ha una 4060 Ti,
riguarda soprattutto chi non ha niente.

### L'ultima decisione della giornata

A fine giornata la domanda su `models.json` ha avuto una risposta piu' larga
di quella che avevo posto: non «quale modello consigliare», ma **chi puo'
scaricarlo**. Senza scheda video l'installatore non deve nemmeno offrire il
passo; al suo posto un suggerimento di riprovare piu' avanti, dalla
configurazione, con un modello a pochi parametri attivi.

Vale la pena scrivere perche' e' piu' forte di un avvertimento. Oggi
l'installatore la scelta la offre lo stesso e scrive accanto «servono N GB di
VRAM: andra' piano». Con i numeri di stasera quella riga e' una bugia
gentile: per un denso da 27B non e' «piu' piano», sono tredici gigabyte
scaricati per ottenere un programma che non si apre piu'. Un avvertimento piu'
grosso non ripara niente — chi installa clicca avanti, e ha ragione a farlo,
perche' gli abbiamo appena detto che la cosa e' possibile. **La forma giusta
di dire «non farlo» e' non offrirlo.**

Ed e' anche l'unico punto della giornata in cui la responsabilita' dell'utente
non c'entra. NOVA e' fatta perche' chi la usa possa chiederle qualsiasi cosa e
risponderne: il principio e' che piu' lo strumento e' potente, piu' chi lo
impugna e' responsabile. Ma questo non e' un utente che sceglie un rischio —
e' un utente che non ha modo di sapere che sta scegliendo. Non gli si sta
togliendo una liberta': gli si sta togliendo una trappola, e la strada resta
aperta dalla configurazione per chi sa cosa sta facendo.

Restano due cose da definire, e sono la ragione per cui non l'ho scritto
stasera. La soglia va detta in **parametri attivi**, non in gigabyte — il MoE
da 26B usabile in CPU ne pesa dodici, e un denso da 7B che ne pesa quattro
andrebbe piu' piano di lui — e quel campo in `models.json` oggi non c'e'. E
l'esempio proposto va misurato prima di finire in un messaggio: su questo
disco di Bonsai 27B c'e' solo il proiettore visivo, non il modello. Oggi si e'
visto due volte cosa succede alle promesse non cronometrate; sarebbe buffo
chiuderla scrivendone una nuova.

### Bonsai, e il criterio che avevo scritto male

L'esempio proposto per il suggerimento — Bonsai 27B — andava verificato prima
di finire in un messaggio, e verificandolo ha corretto una cosa che avevo
scritto io un'ora prima.

Non e' un MoE. E' un **denso da 27B derivato da Qwen3.6-27B con i pesi portati
a un bit** (Q1_0_g128, 1,125 bit per peso): 3,8 GB di file, contro i 53,8
della versione a sedici bit, e dichiara l'89,5% del punteggio dell'originale
su quindici prove.

E qui casca il criterio. Avevo scritto che la soglia si esprime in «parametri
attivi sotto i quattro miliardi». E' sbagliato — o meglio, e' il caso
particolare di una regola piu' semplice che non avevo visto perche' avevo
guardato solo modelli quantizzati allo stesso modo.

Generare un token, a una richiesta per volta, non e' un lavoro di calcolo: e'
**leggere i pesi dalla memoria**. La velocita' e' `banda / byte letti per
token`, e i byte letti sono i parametri che si accendono **moltiplicati per
quanti bit ciascuno occupa**. La quantizzazione entra nel conto quanto
l'architettura, e un denso a un bit puo' finire nella stessa categoria di un
MoE a tre bit.

Le due misure di stasera si spiegano con questa formula e con una sola banda:

| | byte letti per token | tok/s in CPU | banda implicita |
|---|---|---|---|
| Qwen3.8 27B Q4_K_M (denso) | 15,7 GB | 1,8 | ~28 GB/s |
| Gemma 4 26B-A4B Q3_K_XL (MoE) | ~3,7 GB | 7,6 | ~28 GB/s |

Che le due righe diano la stessa banda e' cio' che rende il modello di costo
credibile: non e' una spiegazione costruita a posteriori su un numero solo.
Si nota anche che il MoE non legge il quindici per cento del file, che sarebbe
la proporzione dei parametri attivi — ne legge circa un terzo, perche'
attenzione e strati condivisi si rileggono comunque a ogni token.

Applicata a Bonsai la formula prevede **circa 7,4 token al secondo in CPU su
questa macchina**: praticamente identico al Gemma. Il suo vantaggio non
sarebbe la velocita', sarebbe la qualita' a parita' di byte letti. E' una
previsione scritta apposta per essere smentita, il giorno in cui si potra'
misurarla.

**E poi ho sbagliato la conclusione, e la correzione e' arrivata in tre
minuti.** Avevo scritto che il modello era inutilizzabile: la scheda di
`prism-ml` dice di clonare la loro fork di llama.cpp per i kernel
`Q1_0_g128`, e da quella riga avevo dedotto che a monte il formato non
esistesse. Poi e' arrivato il secondo collegamento —
`lmstudio-community/Bonsai-27B-GGUF`, che dichiara una riquantizzazione fatta
con gli attrezzi standard e «validated with llama-server» — e la verifica e'
costata un comando, sul binario che sta gia' in `runtime/`:

    llama-quantize --help
      40  or  Q1_0    :  1.125 bpw quantization

C'e' gia'. Nella build che NOVA scarica, con esattamente la larghezza che la
scheda dichiara. La fork serve ai loro kernel ottimizzati — e'
un'accelerazione, non un requisito.

Quindi Bonsai e' una candidatura vera, e con tre proprieta' che la rendono
piu' interessante del solo peso: e' **multimodale** (l'`mmproj` c'e', quindi
le schermate funzionano anche col cervello di casa, che oggi e' un vantaggio
del solo Qwen), starebbe **tutta in VRAM con dodici gigabyte di margine** su
una scheda da sedici, e la formula le prevede circa 7,4 token al secondo in
CPU. Resta da misurarla, ed e' un download da 3,8 GB.

**La lezione di metodo vale piu' del modello.** La conclusione sbagliata
veniva dal README di chi ha interesse a mandarti sulla propria fork, e l'ho
scritta senza interrogare lo strumento che stava sul disco a due metri. Un
comando. E' la stessa cosa che ho ripetuto tutto il giorno agli altri — i
quattro byte del GGUF che promettevano piu' di quello che facevano, la
promessa in CPU mai cronometrata, il ripiego sulla quota mai partito — e
l'ho rifatta io su una fonte scritta invece che su un pezzo di codice. **Una
documentazione non e' una misura**, nemmeno quando e' la documentazione
ufficiale di chi il software l'ha scritto; anzi, meno che mai quando quella
documentazione ha una preferenza su dove mandarti.

Due note sulle fonti, perche' e' la seconda volta in una sera. Il primo
collegamento era la variante **MLX**, che e' formato Apple Silicon e non gira
su Windows: il fratello utile e' il GGUF. E la scheda di `prism-ml` dice
denso mentre un articolo che gira lo definisce MoE con 3B attivi: si e'
tenuta la scheda, che e' la fonte primaria, e si e' scritto che c'e' un
disaccordo invece di sceglierne una in silenzio.

### Quello che questa giornata ha insegnato

Tre cose si ripetono abbastanza da meritare di essere scritte.

**I difetti peggiori non erano quelli che si cercavano.** La chiave nel
messaggio d'errore, il ripiego mai partito, le trentadue estensioni non
scrivibili, l'orb che non riceveva mai lo stato: tutti trovati mentre si
faceva altro. Nessuno di questi sarebbe emerso da una lista di cose da fare —
sono emersi facendo.

**Provare sulla macchina vera trova cose che i test non trovano.** La
tabella codici 850, il collegamento che puntava alla finestra sbagliata, il
guscio piu' vecchio della pagina. Tutti visibili in tre secondi guardando, e
invisibili a una suite verde.

**Una funzione documentata non e' una funzione provata.** Il ripiego sulla
quota stava nel README con tanto di esempio di output. Non era mai partito.

**Un guasto che non solleva e' peggio di uno che solleva.** Il ripiego sulla
quota non partiva, i raschiatori tornavano vuoti, l'orb non riceveva mai lo
stato: tre cose diverse con la stessa forma — niente si rompe, quindi niente
lo dice, e la funzione risulta presente per anni senza esserci.

**E misurare una volta non basta: bisogna misurare il pezzo giusto.** «La
memoria costa 25 ms» era vero e inutile. Sotto c'era un BM25 da quattro
microsecondi e una scansione di cartella da ventidue millisecondi, e la
differenza fra le due decide se la cura e' un porting o una riga.

**E per il disegno, guardare non si sostituisce.** Il pannello e' stato reso
in Chromium a ogni passaggio: buchi nella griglia, schede sbilanciate e una
volta l'HTML rotto, tutti evidenti in un'occhiata e invisibili a una prova
che legge il testo del file.


## 31 agosto 2026 — quinto colpo: il motore

Il criterio di ieri sera diceva quale pezzo viene dopo: **cosa deve
funzionare prima del primo avvio**. Fatti i dischi, i modelli e le schede
video, mancava l'altra meta' — un modello non basta, ci vuole il motore che
lo fa girare, e fra un llama-server compilato con CUDA e uno per la CPU ci
sono i dieci volte di ieri.

`nova-modelli::motore` fa tre cose: trova gli eseguibili, capisce con che
cosa sono stati costruiti, e li mette in ordine. Duecento righe. E come le
altre volte, la parte interessante non e' il codice: e' quello che il codice
vecchio nascondeva.

### Tre difetti, un errore solo

Il modulo Python ne aveva tre, e a guardarli in fila sono lo stesso:
**una stringa usata al posto di una struttura**.

**«Dentro» chiesto a un prefisso.** I binari dentro `runtime/` del progetto
hanno la precedenza assoluta — sono gli unici di cui si conosce la
provenienza — e la prova era `str(exe).startswith(str(radice / "runtime"))`.
Un prefisso non e' un percorso: `runtime-vecchio`, `runtime_backup` e
`runtime2` passavano tutti. Chi tiene una copia del motore che funzionava
prima di aggiornarlo — e il `.gitignore` di questo progetto dice esplicitamente
che qualcuno lo fa — si sarebbe ritrovato la copia vecchia promossa sopra
tutto il resto, in silenzio. E' il `bin/` del `.gitignore` di ieri, in un
altro file, ventiquattro ore dopo.

**Un nome cercato come sottostringa.** L'acceleratore si indovinava con
`"cuda" in str(percorso).lower()`. Chi si chiama Cudale e tiene i motori in
casa sua si vedeva classificare come CUDA anche quello per la CPU — e la
classificazione decide l'ordine, quindi NOVA avrebbe scelto per prima la cosa
piu' lenta credendola la piu' veloce. Ora si guardano i componenti del
percorso, spezzati anche sui trattini.

**Una versione cercata dappertutto.** `re.findall` sul percorso intero
raccoglieva anche i numeri delle cartelle piu' in alto: chi tiene i motori
sotto `C:\v1.2.3\` li avrebbe ordinati per il nome del nonno. La versione sta
dove i nomi la mettono davvero, in coda alla cartella del binario.

E una quarta, che non e' un difetto ma un confine: si cercava
`llama-server.exe`, con l'estensione scritta a mano. Su Linux e su macOS quel
file non esiste, quindi non si trovava niente e NOVA concludeva che non ci
fosse un motore. Insieme all'estensione delle librerie (`.dll`, `.so`,
`.dylib`) sono due righe che tolgono un pezzo di Windows.

Tutto corretto **da tutte e due le parti**, come per il GGUF a meta': il
Python e' quello che gira oggi, e un difetto conosciuto lasciato in piedi
«tanto poi lo togliamo» e' un difetto in produzione.

### E una che ho scritto io mentre le correggevo

Scrivendo la regola nuova per i nomi ho messo `w.starts_with(radice)`, e la
mia stessa prova l'ha bocciata in trenta secondi: `cudale` comincia per
`cuda`. Avevo riscritto il difetto che ero venuto a togliere, nella funzione
che lo toglieva.

La regola giusta ha una piega che non avevo visto: **non basta nemmeno il
confronto esatto**, perche' `cuda12` e' CUDA — le versioni si attaccano al
nome. Quindi «la parola intera, oppure la parola seguita da sole cifre». E'
il tipo di dettaglio che non si trova pensando: si trova scrivendo prima la
prova con i due casi che devono dare risposte opposte.

### I nomi veri, che erano gia' li'

Le prove non usano nomi inventati: usano quelli che stanno su questa
macchina, letti prima di scrivere il codice.
`llama.cpp-win-x86_64-vulkan-avx2-2.31.2`, `-2.28.2`, `-2.8.0`. Quel `2.8.0`
e' il caso che serviva: per una stringa viene **dopo** `2.31.2`, per dei
numeri prima. Se avessi inventato tre versioni da zero, con ogni probabilita'
avrei scritto 1.0, 2.0, 3.0 e non avrei provato niente.

Cinquantaquattro controlli nel banco, tutti verdi, e le quarantasei prove
della suite pure.

### Il catalogo, e il vincolo che avevo dimenticato

Con il gruppo «cosa c'e' su questo PC» finito, restava da scrivere la
decisione di ieri sera: senza scheda video l'installatore non offre il
modello locale. Il conto sta in `nova/catalogo.py`, e l'installatore lo
interroga come gia' fa per la ricerca dei GGUF — due copie della stessa
regola sono due regole destinate a divergere, e qui divergere vorrebbe dire
far scaricare a qualcuno tredici gigabyte che non gli servono.

La soglia e il campo nuovo (`frazione_letta`) stanno in `models.json` e non
nel codice, per la stessa ragione per cui ci stanno i modelli: quando
arriveranno misure da altre macchine si cambia il file, non si fa una
release.

**Ma i vincoli erano due, e ne avevo visto uno.** Se n'e' accorta una prova
che sbagliava per il motivo giusto. Avevo scritto che con un MoE finto a due
varianti — 15 GB e 12 GB — si sarebbe dovuta offrire quella da 12; il codice
offriva quella da 15, ed **era il codice ad avere ragione sulla velocita'**:
15 × 0,31 fa 4,65 GB per token, sotto la soglia. La mia aspettativa era
sbagliata.

Inseguendo il perche' l'avessi scritta cosi', pero', e' venuto fuori che
avevo in testa una cosa vera che non avevo messo nel codice: **sulla GPU il
file sta in VRAM, sul processore sta in RAM**. Tutto. E accanto ci devono
stare Windows, il browser e NOVA stessa. Quindici gigabyte di modello su una
macchina da sedici entrano sulla carta e in pratica la mandano a paginare su
disco: un altro modo di essere lentissimi, stavolta con la ventola accesa.

Adesso i vincoli sono due — la velocita' e lo spazio — e i rifiuti sono due
frasi diverse, perche' chi ha poca RAM puo' comprarne e chi ha un modello
troppo denso no.

E' la seconda volta in due giorni che una prova rossa non indica un difetto
del codice ma un buco nella mia idea di cosa stessi provando. La prima volta
(il filtro delle date del registro) la prova era sbagliata e basta; questa
era sbagliata **e** aveva ragione. Vale la pena distinguerle: quando
un'aspettativa e' sbagliata conviene chiedersi da dove veniva, prima di
correggerla e passare oltre.

**Una nota su come l'ho provato.** `install.ps1` non si esegue mai — quello
script agisce sul sistema, e una volta l'ho imparato nel modo peggiore
disinstallando NOVA da questa macchina. La prova esercita la funzione che
decide e poi **legge** l'installatore per controllare che la usi davvero, con
un controllo che fallirebbe se qualcuno rimettesse la vecchia riga «scarico
la variante piu' leggera». La sintassi di PowerShell si verifica con il
parser, che legge e non esegue.

### Di cosa e' fatto NOVA, e i quattro elenchi che non erano d'accordo

CMP-14 diceva una cosa sola: su questa macchina l'avvio automatico punta al
prodotto della compilazione e l'installatore punta a `bin\`, due file che si
possono disallineare. Andandoci dentro erano **quattro** elenchi di cosa e'
fatto NOVA, scritti a mano in posti diversi: la CI che raccoglie i binari,
l'installatore che controlla di averli, i processi da fermare nella
disinstallazione, e `build.ps1` — che non ne copiava nessuno.

E si erano gia' disallineati, ieri, per mano mia. Aggiungendo `nova-schede`
ho aggiornato la CI e non l'installatore. Nessun errore, nessun avviso:
`Core-Presente` continuava a dire di si', perche' controllava tre nomi su
quattro. Su questa macchina il binario c'era comunque, che e' esattamente il
motivo per cui non me ne sono accorto.

La cura e' quella che il progetto usa gia' per i modelli: **non e' codice, e'
un dato**. `core/binari.json`, e lo leggono tutti. `build.ps1` pubblica in
`bin\` dopo ogni compilazione, cosi' chi sviluppa fa girare quello che gira
all'utente — che era il punto di CMP-14 prima ancora che scoprissi il resto.

**La parte che conta e' la prova, non la correzione.** Correggere quattro
elenchi e' facile; impedire che diventino cinque no. `test_binari.py`
confronta l'elenco con i bersagli veri del workspace nelle due direzioni: chi
aggiunge un eseguibile e non lo mette nell'elenco trova la suite rossa, e cosi'
chi scrive un nome che non esiste. L'ho verificata togliendo `nova-schede` e
poi aggiungendo un `nova-inventato`, per vedere che diventasse rossa davvero e
non solo che fosse verde quando tutto e' a posto — una rete che non si e' mai
vista scattare non e' una rete, e' una decorazione.

C'e' un caso che ho lasciato in piedi di proposito: l'installatore tiene un
elenco di ripiego per quando il file non c'e', perche' puo' essere scaricato
da solo e uno che si ferma per un dato mancante e' peggio. Ma il ripiego e'
proprio la cosa che invecchia di nascosto — quindi non l'ho vietato, l'ho
**verificato**: la prova pretende che dica le stesse cose del file. La prima
versione della prova lo proibiva e basta, ed era la risposta pigra.

### E provandolo per davvero, un'altra frase in inglese

Ho lanciato `build.ps1` con NOVA aperta. Dopo un minuto e mezzo:

    error: failed to remove file `...\nova-shell.exe`
    Caused by: Accesso negato. (os error 5)

piu' un traceback di PowerShell. `cargo` non puo' sovrascrivere un programma
in esecuzione e Windows glielo nega: e' giusto che fallisca. Non e' giusto
**come** lo dice — il nome di un errore invece di un messaggio, dopo novanta
secondi di attesa. E' D28, che finora avevo applicato solo al codice che parla
all'utente, mentre `build.ps1` parla a chi sviluppa, che e' comunque una
persona.

Adesso guarda prima se NOVA sta girando — usando l'elenco nuovo, che e' il
suo terzo mestiere — e lo dice in un secondo, in italiano, con cosa fare.

Una piega che stavo per sbagliare: la prima versione bloccava anche
`-Controlla`. Ma `cargo check` fa tutto il lavoro del compilatore **tranne**
scrivere i binari, quindi con NOVA aperta funziona benissimo — ed e' proprio
cio' che serve a chi vuole sapere se il codice sta in piedi senza chiudere
l'assistente che sta usando. Fermarlo avrebbe tolto l'unica cosa che si
poteva ancora fare. Provata con NOVA aperta: `-Controlla` passa in diciotto
secondi, il build si ferma subito.

### Sesto colpo: la scala, cioe' cosa esce dal PC

`nova-scala` porta in Rust la parte di `routing.py` che **decide**: l'ordine
dei gradini, le salite obbligate per categoria, i ripieghi a quota esaurita,
il tetto di spesa, i confini di parola.

Vale la pena dire perche' questo pezzo e' diverso dagli altri cinque. Le
ricette, se sbagliano, sbagliano un suggerimento; il BM25 sbaglia un
ordinamento; il registro sbaglia una candidatura che non si ritrova — grave, e
lo scrissi. Questo sbaglia **la porta di casa**. La frase su cui NOVA sta in
piedi e' «niente esce dal PC finche' qualcuno non delega davvero», e qui c'e'
il codice che la mantiene o la rompe.

Fuori sono rimaste due cose di proposito, perche' non sono decisioni: chiedere
a un cervello vero se e' a consumo (si costruisce, non si decide) e la delega
in se'. Dentro c'e' solo la matematica.

### La stella che apriva la porta a tutti

Il banco e' partito con due righe rosse. Una era mia, e la dico subito perche'
e' il solito: avevo scritto un'assertiva che pretendeva troppo, e il modo
giusto di provare «la categoria scritta male non scatta» era un compito che
non incontra nessuna parola, non una condizione con tre or.

L'altra era un difetto vero, e nel Python.

`_parola_presente` accetta una stella in coda per dire «e i suoi derivati»:
`cancell*` prende «cancellerebbe». L'implementazione toglie la stella e cerca
`\b` + il gambo. Con **`*` da solo** il gambo e' vuoto, quindi il pattern
diventa `\b` e basta — e `\b` trova un confine in qualunque testo non vuoto.
Una categoria configurata con `parole: ["*"]` scattava percio' su **ogni**
compito, mandandolo sul gradino che quella categoria impone. Fuori dal PC.

La cosa che la rende brutta e' che il codice **gia' si difende** da questa
trappola, due funzioni piu' sotto: una categoria senza parole e senza soglia
viene scartata proprio perche' scatterebbe sempre, e c'e' il commento che lo
spiega. Solo che chi scrive `parole: ["*"]` pensando «tutte le parole» supera
quel controllo — la categoria le parole ce l'ha — e finisce nello stesso posto
per un'altra strada. La difesa c'era e guardava dalla parte sbagliata.

E' anche una lezione su chi paga l'errore. Non e' l'utente che ha scritto male
la configurazione a subirne le conseguenze in modo visibile: la sua NOVA
funziona, anzi risponde meglio, perche' usa sempre il modello piu' forte. Il
prezzo e' che i suoi dati escono di casa e la bolletta cresce, e nessuna delle
due cose si annuncia. **Un difetto che migliora l'apparenza e' il piu' difficile
da trovare guardando.**

Corretto da tutte e due le parti, con la prova che passa la configurazione
trappola a tutti e dodici i compiti di prova e pretende che nessuno salga.

### Un dettaglio che non e' un dettaglio: i confini di parola in italiano

Portare `\b` senza portarsi dietro una libreria di espressioni regolari vuol
dire decidere a mano cosa e' una lettera. In Python `\b` su una stringa usa i
caratteri di parola **Unicode**, quindi `à`, `è`, `é` sono lettere. Se in Rust
avessi usato `is_ascii_alphanumeric` — che e' la scelta che viene per prima —
«perché» si sarebbe spezzato in «perch» + «é», e i confini sarebbero caduti in
mezzo alle parole. Su un testo italiano, cioe' la lingua in cui la gente
scrive i compiti a NOVA, avrebbe sbagliato di continuo.

C'e' anche un piccolo pozzo piu' in basso: cercando la prossima occorrenza
bisogna avanzare di **un carattere**, non di un byte. Con `da + 1` un taglio
puo' cadere in mezzo a una lettera accentata e far esplodere la ricerca. Ci
sono due prove apposta, e una passa una stringa di sole `à`.

Trenta controlli nel banco, quarantanove file di prova, tutti verdi.

### Il taglio che si rifaceva a ogni turno

OTT-4 e OTT-5 erano scritte come due voci: «`--cache-reuse` serve perche'
`trim_history` taglia in mezzo» e «ripensare `trim_history`». Sono la stessa
cosa vista da due lati, e misurandole e' venuto fuori che la prima era la cura
sbagliata per un difetto piu' grosso di quello che credevo.

`trim_history` tiene il messaggio di sistema e gli ultimi cinquantanove, e
butta cio' che sta in mezzo. Che sia il posto peggiore lo sapevamo: la cache
del prefisso vale finche' i token in testa sono gli stessi, e spostare la
seconda riga invalida tutto il resto. Quello che non avevo visto e' **la
frequenza**. Si tagliava fino a `tetto - 1`, cioe' si tornava esattamente sul
filo; il turno dopo aggiunge due messaggi, si supera di nuovo, si taglia di
nuovo. Contati: dal trentesimo turno in poi si taglia **a ogni turno** —
trentuno tagli su sessanta.

Il che vuol dire che oltre la mezz'ora di conversazione NOVA perdeva la cache
e non la riprendeva **piu'**, pagando il prompt da capo a ogni risposta per
il resto della sessione. Non si rompeva niente. Non lo diceva nessuno.
Diventava lenta e restava lenta, e chi la usava avrebbe pensato «si e'
appesantita», che e' il modo in cui si accetta un difetto invece di
segnalarlo.

`banco_taglio.py` lo misura invece di dedurlo — Gemma 4 26B-A4B, ottantuno
messaggi, 15.379 token di prefisso:

| | token rielaborati | prompt |
|---|---|---|
| a caldo, prefisso intatto | 10 | 130 ms |
| dopo il taglio di prima | 2.854 | 1.786 ms |
| e il turno seguente | 2.738 | **1.748 ms** |
| col fondo, dopo il taglio | 1.898 | 1.240 ms |
| e il turno seguente | 38 | **231 ms** |

Le righe che contano sono la terza e la sesta. Col taglio di prima il turno
dopo costa quanto quello del taglio: non guarisce. Col fondo, il turno dopo
torna a duecento millisecondi: guarito. Sette volte e mezzo, su un modello
veloce — su Qwen, che elabora il prompt quattro volte piu' piano, sarebbero
sette secondi a turno.

**E `--cache-reuse` non serve**: 1.745 contro 1.771 millisecondi, dentro il
rumore. La ragione e' istruttiva e vale piu' del numero. Quel flag riusa i
pezzi di cache che stanno **prima** del punto in cui il prefisso diverge; qui
la divergenza e' subito dopo il messaggio di sistema, quindi prima non c'e'
niente da riusare. La voce OTT-4 era scritta come «serve perche' tagliamo in
mezzo» — ed era vero il perche' e sbagliata la conclusione. Non si compensa
con un flag un taglio fatto nel posto sbagliato: si sposta il taglio.

La cura e' un fondo. Superato il tetto si scende a quaranta invece di fermarsi
a cinquantanove: tre tagli su sessanta turni invece di trentuno, e nei turni
in mezzo il prefisso resta valido. Non cambia cosa si butta, cambia quanto
spesso — e il prezzo, buttare di piu' in un colpo solo, si paga volentieri,
perche' la memoria vera di NOVA non e' quella finestra, e' il vault.

### E la prova che misurava un'imitazione

Scrivendo `test_taglio.py` ho voluto confrontare «prima» e «ora», e per avere
il «prima» ho passato alla funzione nuova un fondo pari al tetto, pensando che
si comportasse come la vecchia. Non si comporta: la funzione nuova riporta il
fondo dentro i limiti apposta, quindi misuravo qualcosa di gia' mezzo
corretto. Il confronto diceva sedici tagli invece di trentuno — meta' del
difetto, che sembra un numero plausibile e per questo non salta all'occhio.

Ho copiato il codice vecchio dentro la prova, testualmente. **Il paragone col
passato si fa col passato, non con una sua imitazione.**

La stessa cosa valeva per il banco: calcolava il taglio nuovo con una copia
della logica invece di chiamare `Agent.trim_history`. Una prova che misura una
parafrasi misura la parafrasi — e se domani la funzione vera cambia, il banco
continuerebbe a dire che va tutto bene.

E c'e' una terza correzione, piu' piccola, arrivata dallo stesso giro. La
prima difesa che avevo messo contro un fondo scritto male era `tetto - 2`:
sembra prudente e non lo e'. Con quella distanza si taglia a turni alterni
invece che a ogni turno, cioe' **meta' del difetto invece della sua assenza**.
Adesso il fondo non puo' superare i tre quarti del tetto, che sono una decina
di turni di respiro. Una difesa che lascia passare la meta' del problema e'
una difesa che si e' scritta per sentirsi a posto.

### La finestra si contava in messaggi e il limite era in token

Il taglio a messaggi era corretto e non bastava, e me ne sono accorto per
caso: la conversazione finta del banco pesava 15.379 token e il contesto ne
tiene 16.384. Il 94%. Con quaranta scambi di due righe. E allora la domanda
ovvia: che succede a sfondarlo?

Nessuno l'aveva mai guardato. L'ho messo nel banco:

    request (102953 tokens) exceeds the available context size (16384 tokens)

**Dodici scambi**, non sessanta, ognuno con dentro il contenuto di un file
letto — cioe' il caso normale, non quello patologico. Centomila token contro
sedicimila. E `trim_history` non scattava nemmeno, perche' erano venticinque
messaggi su un tetto di sessanta.

La finestra si contava in **messaggi** e il limite del modello e' in **token**:
due unita' diverse che non si parlavano. Sessanta messaggi possono essere
trecento token o centomila. All'utente arrivava un JSON in inglese.

Adesso ci sono tre cose che prima non c'erano: una stima dei token (calibrata
su due misure vere, 3,88 e 4,37 caratteri per token — si tiene la piu' bassa,
perche' sbagliare per eccesso taglia un po' presto e sbagliare per difetto
sfonda), un taglio che rispetta lo spazio davvero disponibile, e un messaggio
in italiano per quando succede lo stesso.

**E il conto dello spazio disponibile e' la scoperta dentro la scoperta.**

| | token | quota del contesto |
|---|---|---|
| messaggio di sistema | ~5.200 | 32% |
| schemi dei sessanta tool | ~6.900 | 42% |
| riserva per la risposta | 1.024 | 6% |
| resta alla conversazione | ~3.300 | **20%** |

Il prefisso fisso si mangia i tre quarti del contesto. Questo ribalta OTT-8,
che diceva «gli schemi dei tool stanno nella cache, quindi accorciarli vale
poco». E' vero per la **velocita'** e falso per la **capienza**: quei token
sono gia' pagati in tempo e non lo sono in spazio. Sono due valute diverse, e
avevo guardato solo quella che si misura col cronometro.

### Quattro errori miei in un'ora, e sono tutti lo stesso

Questa correzione mi ha fatto sbagliare quattro volte, e le scrivo perche' a
guardarle in fila hanno una faccia sola: **avevo verificato la forma e non il
percorso**.

**Il taglio a token stava dopo un `return`.** L'avevo messo in fondo a
`trim_history`, dopo il controllo `if len(messaggi) <= tetto: return`. Cioe'
non veniva mai eseguito **nel solo caso per cui l'avevo scritto**: dodici
scambi sono venticinque messaggi, passano di li', e uscivano dalla porta prima
di arrivare al pezzo nuovo. Il codice era giusto, il posto no.

**Il guardiano `<= 2` saltava il caso limite.** «Con due messaggi non c'e'
niente da fare» — falso: non c'e' niente da *togliere*, ma c'e' ancora da
*accorciare*, ed e' proprio il caso del file enorme.

**Un ciclo che ovviamente finisce e non finiva.** Accorciando tenevo
millecinquecento caratteri in testa e in coda e ci scrivevo in mezzo quanti ne
avevo tolti. Alla seconda passata restavano da togliere ottanta caratteri e la
scritta ne aggiungeva ottanta: il testo si accorciava e ricresceva, per
sempre. La prova si e' appesa, ed e' cosi' che l'ho scoperto — non
leggendolo. Adesso la lunghezza si **calcola** invece di essere fissa, e c'e'
una seconda condizione d'uscita («se non ho guadagnato niente, smetto»), che
e' quello che si mette quando una condizione sola si e' gia' vista sbagliare.

**E una prova che diceva il falso.** Confrontavo i primi tre messaggi prima e
dopo, ma dopo il taglio ne restavano due: confrontavo una lista di due con una
di tre e leggevo «la testa si e' mossa» mentre non si era mossa affatto.

C'e' anche una quinta cosa, che non e' un errore ma un modo di sbagliare che
si e' ripetuto tre volte in mezz'ora. Le classi finte delle prove prendevano i
metodi di `Agent` uno per uno (`trim_history = Agent.trim_history`), e ogni
metodo nuovo le rompeva con un `AttributeError` che non c'entrava niente con
cio' che stavano provando. Adesso **ereditano**. E' la stessa lezione
dell'elenco dei binari di stamattina: una copia scritta a mano di cio' di cui
una cosa e' fatta si disallinea sempre, e la si scopre dal lato sbagliato.

Alla fine, sul modello vero: dove prima c'era `HTTPError 400`, adesso ci sono
due messaggi, 1.580 token e una risposta in un secondo.

### Settimo colpo: i guasti, e un buco che avevano tutti e due

`nova-guasti` e' il pezzo che serve a tutti gli altri: quando il Python sara'
andato via, qualunque parte di NOVA che debba dire «non ci sono riuscito»
dovra' poterlo dire come lo dice NOVA, non come lo dice il sistema operativo.
Le frasi, la tabella degli errori di Windows, i nomi dei pacchetti da
installare — e `senza_chiavi`, che non e' cortesia ma sicurezza.

Il confronto e' andato liscio sulle frasi: dodici guasti per due, con e senza
premessa, gli errori di Windows numero per numero, i nomi dei pacchetti.
Tutto identico al primo colpo.

Poi c'e' stata la parte che conta.

### La prova che non chiede l'accordo ma il risultato

Sul mascheramento delle chiavi non ho scritto la prova solita — «le due parti
dicono la stessa cosa» — e per una ragione che si e' rivelata giusta per il
motivo sbagliato. L'avevo scritta cosi' perche' **coprire di piu' e' un
fastidio e coprire di meno e' una chiave che esce**: sono due errori
asimmetrici, quindi pretendere l'uguaglianza sarebbe stato pretendere la cosa
sbagliata. La prova chiede due cose diverse: che il Rust non copra **meno** del
Python, e che di ogni segreto messo dentro **non resti niente da nessuna delle
due parti**.

E' la seconda a essere diventata rossa, su tutte e due.

    Authorization: Bearer abcdefghijklmnop1234567890

Non lo copriva nessuno. «Authorization» non finisce per key, token o secret;
«Bearer» nemmeno; e il valore non ha un prefisso noto. Ed e' il modo **piu'
comune** in cui una chiave finisce dentro un messaggio d'errore o una
richiesta registrata: e' l'intestazione HTTP che la trasporta.

La cosa da tenere non e' il buco, e' come si e' visto. Le due implementazioni
erano **d'accordo**, quindi qualunque confronto fra loro sarebbe passato: sei
pezzi di cantiere fatti bene, un metodo che ha trovato una decina di difetti,
e su questo sarebbe stato cieco per costruzione. Un confronto trova le
**differenze**; per trovare gli errori condivisi bisogna chiedere qualcosa al
risultato, non all'accordo.

E' anche il motivo per cui `test_binari.py` di stamattina confronta l'elenco
col workspace e non con una seconda copia dell'elenco, e per cui la prova del
GGUF a meta' guarda se il file arriva dove dice invece di guardare se i due
lettori concordano. Le avevo scritte cosi' d'istinto; adesso so perche'.

Corretto da tutte e due le parti: `bearer`, `authorization`, `password`,
`passwd` fra le parole spia, e il confronto ora insensibile alle maiuscole,
perche' quell'intestazione si scrive in tre modi diversi a seconda di chi la
manda.

### Una divergenza tenuta apposta

Le due parti non mascherano allo stesso modo, e va detto. Il Python sostituisce
tutta la corrispondenza, quindi `api_key: sk-...` diventa `[chiave]`; il Rust
tiene la parola e il separatore e copre solo il valore, quindi diventa
`api_key: [chiave]`. La seconda si legge e la prima no — chi guarda un
registro vuole sapere **quale** segreto e' stato coperto, non solo che ce n'era
uno. Non l'ho uniformata perche' e' un miglioramento, e la prova non la
segnala perche' non pretende l'uguaglianza: pretende che il Rust non copra
meno, e coprire meglio lo stesso valore non e' coprire meno.

## 1 settembre 2026 — le voci che non aspettavano nessuno

Detto che la seconda macchina per ora non c'e', la cosa utile non era
scegliere un'altra voce: era rileggere quelle che avevo messo in attesa.
Dieci voci di compatibilita' su dieci portavano l'etichetta «serve un altro
PC», e almeno tre non l'hanno mai meritata. **I percorsi ostili si
costruiscono qui.**

Questa macchina ha quelli facili — un nome utente corto, niente OneDrive, niente
accenti — ed e' precisamente per questo che nessuno di quei casi era mai stato
esercitato. L'etichetta non descriveva la voce: descriveva la mia distrazione.

`test_percorsi_ostili.py` costruisce sei cartelle che rompono cose diverse, e
ognuna per un motivo suo: gli spazi rompono chi concatena una riga di comando
invece di passare una lista; gli accenti rompono chi apre un file con la
codifica di sistema; l'apostrofo rompe le virgolette di PowerShell ed e'
comunissimo in italiano; le parentesi e la `&` sono metacaratteri di shell.

**Tutto verde al primo colpo**, ed e' un risultato piu' che una delusione:
vuol dire che passare le radici come **dati** invece che come stringhe di
comando — scelta fatta giorni fa per poter provare con una cartella finta — ha
pagato anche qui, su un problema che non stavo cercando di risolvere.

### Ma il guaio di OneDrive era un altro

La voce diceva «Documenti ridiretto su OneDrive». Cercandolo si scopre che il
meccanismo non e' quello: **non e' il percorso che si rompe, e' che NOVA ci si
installa dentro**. L'installatore mette i modelli sotto la propria cartella, e
la propria cartella e' dove qualcuno ha scompattato il file. Se e' Documenti,
e Documenti e' sincronizzato:

- dodici gigabyte di modello partono verso il cloud, e su un piano gratuito da
  cinque non ci stanno: il messaggio che ne esce parla di quota e non di NOVA;
- il vault viene sincronizzato **mentre** NOVA ci scrive, e nascono le copie
  in conflitto accanto agli originali;
- e con i file su richiesta il modello viene «liberato» per far spazio: resta
  in elenco, diventa un segnaposto vuoto, e llama.cpp trova zero byte.

L'ultima e' la peggiore perche' capita **mesi dopo**, a NOVA che funzionava, e
chi la subisce non ha nessun motivo di collegarla all'installazione.

`nova/cartelle.py` lo riconosce, e l'installatore lo dice **prima** di creare
la cartella — la prova controlla anche l'ordine, perche' un avviso dopo il
fatto e' un rimprovero. Non e' un divieto: la cartella e' dell'utente. Ma la
scelta si fa sapendo.

### Un avviso sbagliato e' peggio di nessun avviso

La prima versione del riconoscimento accettava il nome del servizio seguito da
un trattino secco, per prendere «OneDrive - Acme». Cosi' segnalava anche
`dropbox-export-2024`, che e' una cartella di roba **tirata fuori** da
Dropbox: il contrario di una cartella sincronizzata. La prova l'ha bocciata, e
ha ragione — la seconda volta che un avviso e' sbagliato non lo legge piu'
nessuno, e il terzo che era giusto passa inosservato.

Rileggendo l'elenco dei nomi ci ho anche trovato tre varianti di «iCloud» che
non esistono, e un «sync» talmente generico da segnalare mezzo disco. Scritti
di getto e mai riletti.

### Il verde che vale meno di quello che sembra

I percorsi oltre i 260 caratteri qui funzionano. Ho controllato **perche'**:
`LongPathsEnabled` vale 1 su questa macchina, e il valore di fabbrica di
Windows e' 0. Quindi quella riga verde vuol dire «funziona dove non serviva
che funzionasse», e sulla macchina di chiunque altro fallirebbe.

Adesso la prova legge il registro e lo scrive a schermo. Non l'ho fatta
fallire — non c'e' niente di rotto qui — ma passare in silenzio sarebbe stata
falsa sicurezza: «da me funziona» con un bollino verde sopra, che e' la
versione peggiore perche' si difende da sola.

### E una prova a orologeria

Nel giro completo e' saltata fuori `test_prefisso.py`, che ha annunciato
sedicimila caratteri di differenza nel prompt di sistema — cioe' il prefisso
instabile, cioe' il disastro che ho passato ieri a curare.

Non c'era niente di rotto. Quella prova confrontava il prompt a **ora ferma**
(congelata al 30 agosto) con uno a **ora vera**. Ha funzionato per un giorno
esatto: il giorno in cui le due coincidevano. Oggi la data vera ha un nome di
giorno di lunghezza diversa, lo `zip` si e' disallineato, e tutto quello che
veniva dopo e' risultato diverso.

La cosa che fa piu' impressione e' che venti righe sopra, in quello stesso
file, c'e' scritto: «una prova che fallisce una volta ogni tanto non e' una
prova, e' una che si impara a ignorare». L'avevo scritto io, e due righe dopo
avevo messo una bomba a orologeria. Adesso si confrontano due ore **entrambe
ferme**, scelte perche' il testo abbia la stessa lunghezza, e si guarda **dove
cadono** le differenze invece di contarle.

### CMP-8: Gemma regge, e tutti e due sbagliano la stessa cosa

Quarta voce mal classificata. «Modelli che non sono Qwen: vanno provati o
tolti» stava fra quelle in attesa di un secondo PC, e i modelli sono qui — li
sto misurando da due giorni. Solo che li avevo misurati in **velocita'**, e un
modello puo' fare quaranta token al secondo senza saper chiamare un tool: quei
token non servono a niente.

`banco_cervello.py` chiede un'altra cosa: fra sessanta strumenti, sceglie
quello giusto? E sa anche **non** sceglierne nessuno, quando la domanda si
risponde parlando — che e' il caso che i modelli piccoli sbagliano di piu',
perche' chiamano qualcosa per compiacenza.

| | tool giusti | inventati | mancati | di troppo |
|---|---|---|---|---|
| Gemma 4 26B-A4B | 7 su 8 | 0 | 0 | 0 |
| Qwen3.8 27B | 7 su 8 | 0 | 0 | 0 |

Gemma regge il confronto. La riga del README che lo consiglia adesso ha una
prova sotto invece di una speranza, e la domanda su `models.json` — quale
famiglia sia `consigliata` — perde l'ultimo argomento contrario.

### Ma sbagliano **la stessa** domanda

A «Ricordati che il mio gatto si chiama Ugo» tutti e due chiamano `kb_search`
invece di `kb_note`. Cercano una cosa che l'utente sta dicendo in quel
momento.

Due modelli diversi, addestrati da aziende diverse, che sbagliano identico non
sono due modelli sbagliati: **e' NOVA che glielo sta dicendo male**. E il
banco non poteva dirmelo confrontandoli fra loro — l'avrebbe scritto come «i
due sono d'accordo, tutto bene». E' la stessa lezione delle chiavi di ieri, e
stavolta l'ho vista perche' la prova non chiedeva l'accordo: chiedeva se il
tool scelto fosse quello giusto.

Il sospetto naturale era la lingua. «Ricordati» in italiano e' un imperativo
che vuol dire «memorizza», ma un modello addestrato per lo piu' in inglese
puo' leggerlo come «recall», cioe' cerca. L'ho provato con «Il mio gatto si
chiama Ugo», che e' un'affermazione secca senza nessun verbo ambiguo. Stesso
esito. **Non e' la parola.**

Guardando il prompt di sistema il colpevole sembrava ovvio:

> Prima di chiedere qualcosa che potresti gia' sapere, cerca con kb_search.
> Quando l'utente rivela qualcosa di durevole [...], salvalo con kb_note

`kb_search` arriva per primo e in forma generale; `kb_note` dopo, con
«rivela», che e' passivo. L'ho riscritto mettendo prima il caso di chi
racconta, e ho corretto le descrizioni dei due strumenti.

**Non e' bastato**, e lo scrivo perche' e' misurato e non supposto. La
riscrittura e' piu' chiara e resta, ma il comportamento non e' cambiato. Le
ipotesi che restano, in ordine di costo: l'**ordine** degli strumenti
(`kb_search` compare prima di `kb_note` fra i sessanta, e la posizione pesa);
la **coda del turno**, perche' il banco manda sistema piu' domanda mentre NOVA
aggiunge memoria, procedure e postilla, e il difetto potrebbe stare li' senza
che il banco lo veda; oppure **un solo strumento di memoria** che decida da
se' se scrivere o cercare, invece di due che si somigliano.

E' un difetto che pesa piu' della sua dimensione: «ricordati che...» e' fra le
prime cose che chiunque prova, e il README promette una memoria che sopravvive
alle sessioni. Prometterla e non scriverla e' peggio che non prometterla.

### Due note su come e' andata la misura

**NOVA stava girando.** A meta' dei giri il banco ha cominciato a morire con
un `ConnectionResetError`: il modello di NOVA occupava 8,7 GB di VRAM e il
secondo non ci stava piu' accanto. Non ho fermato niente di suo — il banco ha
imparato `--strati 0`, che lo fa girare sul processore. Piu' lento, ma **quale
tool sceglie un modello non dipende da dove gira**: la risposta e' la stessa,
e la domanda a cui rispondevo non era sulla velocita'.

**E il banco confronta due modelli su una prova sola.** Otto domande non sono
una valutazione: sono un controllo di funzionamento. Non dicono che Gemma e'
bravo quanto Qwen, dicono che entrambi sanno usare gli strumenti di NOVA e che
nessuno dei due ne inventa. Per la voce CMP-8, che chiedeva «provati o tolti»,
e' esattamente quello che serviva.

## 2 settembre 2026 — lo strumento che riesce

COM-11 diceva: «il modello locale senza `mmproj` — `schermo` non deve
rompersi, deve spiegarsi». L'ho letta come una voce sulla robustezza di uno
strumento. Era una voce su una **bugia**.

`schermo` non si rompeva. Scattava la schermata, la salvava, tornava il
percorso: tutto giusto. Poi `_consegna_immagini` vedeva un file immagine
nominato nel risultato e lo allegava alla conversazione, come deve. E li'
finiva bene la parte che si vedeva.

### Cosa dice davvero llama-server

Non l'ho dedotto, l'ho chiesto. Server acceso a mano sulla 8499 con Gemma 4
26B-A4B, `-ngl 0` perche' NOVA aveva la GPU, `--no-warmup` perche' non serviva
generare niente, **senza** `--mmproj`. Una chiamata OpenAI con dentro un JPEG
di un pixel:

    HTTP 500
    {"error":{"code":500,
              "message":"image input is not supported - hint: if this is
                         unexpected, you may need to provide the mmproj",
              "type":"server_error"}}

Buona notizia: il server **non** ignora l'immagine in silenzio. Il modello
cieco non risponde inventandosi cosa c'era sullo schermo — quella era la
paura, e non era fondata. Cattiva notizia: da qui in poi tre cose sbagliate.

**Uno.** `spiega_http` mandava ogni 5xx a «il problema e' dall'altra parte,
non tua. Di solito passa da solo». Questo non passa da solo. E' un file che
non e' stato scaricato, e restera' non scaricato per sempre. Una diagnosi
sbagliata non e' neutra: manda qualcuno ad aspettare.

**Due, ed e' il vero difetto.** Il messaggio con la figura resta in
conversazione. Il turno dopo la rimanda. Fallisce uguale. E quello dopo
ancora. Non e' un turno perso: e' una conversazione che **non riparte piu'**
finche' non la si butta via. Un errore che si ripete a comando e' peggio di
uno che esplode una volta, perche' il secondo lo capisci.

**Tre.** Nessuno chiedeva prima. `runtime._build_args` cercava gia' il
proiettore accanto al modello per decidere se passare `--mmproj`. La risposta
c'era. Chi allegava le figure non la leggeva.

### La cura, nell'ordine in cui conta

Prima **non mandare**: `proiettore_accanto` esce da `_build_args` e diventa
una funzione sua, `vede_il_modello_locale` la usa, e `_consegna_immagini`
la chiede prima di allegare. La stessa condizione con cui si costruisce la
riga di comando decide se la figura parte — se rispondessero in due posti
diversi, prima o poi risponderebbero diverso.

Poi **dirlo al modello**. Non allegare e basta non bastava: il risultato dello
strumento nomina lo stesso un file, e un modello a cui arriva «salvata in
C:\...» e nient'altro racconta volentieri cosa c'era dentro. Al suo posto
arriva una riga che dice tre cose: la figura c'e', non te la posso far vedere,
non dire di averla guardata — e usa `ui.tree`, che legge l'interfaccia come
testo ed e' quello che NOVA preferisce comunque.

Poi **la verita' nell'errore**, per i casi che restano: un server adottato dal
demone, un endpoint di qualcun altro. `senza_vista()` guarda due indizi invece
di uno (la parola `mmproj` e la frase inglese), perche' il codice e' 500,
cioe' la casella dove finisce tutto quello che non ha una casella.

E infine **smurare**: se l'errore arriva lo stesso, si sfilano le immagini
dalla conversazione tenendo il testo, e si riprova una volta. Il turno
finisce invece di lasciare tutto bloccato.

### L'errore che ho fatto scrivendolo

Il ramo nuovo l'ho messo cosi':

    except RuntimeError as e:
        ...
    except LimiteUso as e:
        ...

`LimiteUso` **eredita da** `RuntimeError`. Scritto in quell'ordine, il ramo
nuovo si mangiava la quota finita: il gradino non sarebbe piu' andato in
pausa, il ripiego su un altro fornitore non sarebbe piu' partito, e l'utente
avrebbe ribattuto contro un muro esattamente come nel difetto che stavo
curando. Me ne sono accorto andando a controllare la classe base — non per
prudenza generica, ma perche' aggiungere un `except` sopra un `except` che
c'era gia' e' un posto dove si sbaglia.

In `test_visione.py` c'e' una prova che legge il sorgente di `_giro` e
controlla che `except LimiteUso` compaia **prima** di `except RuntimeError`.
E' una prova brutta e la tengo: la prossima persona che aggiunge un ramo li'
in mezzo non ha modo di sapere questa storia, e la prova gliela racconta.

Una seconda inciampata, piu' piccola e piu' istruttiva. La prova diceva
«non promettere che passa da solo» cercando la sottostringa `passa da solo`.
La risposta giusta e' «**Non** passa da solo». La prova bocciava la cura. Un
test che boccia la risposta corretta e' peggio di nessun test, perche' il modo
piu' rapido di farlo passare e' peggiorare il codice.

### Una nota di attrezzi

`git` dentro la VM Linux, su questa cartella montata, vede LF dove `git` di
Windows vede CRLF: dice 55 file modificati e 9.553 righe cambiate che non
esistono, e lascia un `index.lock` che da li' non si puo' cancellare. Da
Windows la stessa cartella e' pulita. Per lo stato e per i commit si usa
PowerShell.

32 prove nuove, tutte verdi.

## 2 settembre 2026, pomeriggio — quello che resta

Seconda voce chiusa oggi, e anche questa non stava dove diceva la sua riga.

«Disinstallare deve togliere tutto, dire cosa ha tolto e cosa ha lasciato
apposta.» Il primo pezzo c'era da un mese: l'uscita e' una tabella, «avvio
automatico: rimosso», «attivita' pianificate: rimosse (2)», e le attivita'
pianificate sono la cosa che pesa davvero, perche' sono l'unica che
*continua a girare* dopo che il programma non c'e' piu'.

Il secondo pezzo era una frase: «i tuoi dati restano dove sono». Vera. E che
non dice niente, perche' il punto e' **dove**.

### I posti sono tre

Gliel'ho chiesto invece di leggerlo:

    Le credenziali            %APPDATA%\NOVA            dentro
    Il fascicolo              Documenti\NOVA\fascicolo  fuori
    La memoria a grafo        C:\...\NOVA\vault         fuori
    Il registro, i guasti,
    le procedure, l'harness   %APPDATA%\NOVA            dentro
    Il modello                dove l'hai scaricato      fuori, 15,66 GB

`-ConIDati` cancellava `%APPDATA%\NOVA`. Cioe' due dei cinque. Il vault
sopravviveva **in silenzio**, e il vault e' la memoria: chi disinstalla per
ricominciare pulito si ritrovava NOVA che si ricorda tutto. E il modello,
sedici gigabyte, non era nominato da nessuna parte — un disinstallatore che
tace su sedici gigabyte non e' discreto, e' reticente.

### L'elenco non si riscrive

Dentro `install.ps1` la tentazione era mettere una lista di percorsi. Sarebbe
stata la terza volta: l'elenco dei binari, l'elenco delle cartelle
sincronizzate, e adesso questa. Una copia scritta a mano di cio' di cui una
cosa e' fatta si disallinea sempre, e si scopre il giorno in cui qualcuno si
fida.

`nova/dati.py` sapeva gia' tutto: e' il modulo che risponde a «dove sono i
miei dati». Gli ho aggiunto `rendiconto()`, che e' lo **stesso** elenco in
JSON, piu' il modello, piu' per ogni voce la sola cosa che l'installer deve
sapere: *sparisce cancellando `%APPDATA%\NOVA`, si' o no*. L'installer lo
legge — prima di cancellare, che se no i pesi sono tutti zero — e alla fine
stampa cosa resta, con nome, peso, percorso e il comando per toglierlo.

Una scelta che tengo: **fuori da `%APPDATA%\NOVA` non si cancella niente**,
nemmeno con `-ConIDati`. Il fascicolo sono file scritti dall'utente. Il vault
puo' essere una cartella di Obsidian dove ci sono anche le sue note. Un
disinstallatore che cancella una cosa che non ha creato lui e' un
disinstallatore di cui non ci si fida mai piu'. Si dice dov'e' e decide chi
possiede il file.

### Lo strumento che falsava la misura

La prima versione di `_dentro` faceva `figlio.resolve().relative_to(...)`, ed
e' uscita una tabella incoerente: `segreti.dat` e `ricette.json` dentro,
`config.json` e `azioni.jsonl` **fuori** — tutti e quattro nella stessa
cartella. Impossibile.

Non era NOVA. Era il PowerShell da cui stavo misurando: gira dentro un
pacchetto MSIX, e per quei processi Windows reindirizza pezzi di `%APPDATA%`
in `...\Packages\<pacchetto>\LocalCache\Roaming\`. `resolve()` segue il
reinnesto e porta il file **fuori dalla sua stessa cartella**.

Lo strumento con cui misuravo cambiava la misura. Poteva finire in due modi
peggiori: crederci e scrivere codice per un problema che non esiste, oppure
non guardare la tabella e non accorgersi che il confronto era fragile.

La cura e' comunque quella giusta a prescindere dal caso MSIX: il confronto e'
**lessicale**, sui nomi. La domanda vera e' «se cancello questa cartella, se
ne va anche questo file?», e chi cancella una cartella cancella i nomi che ci
stanno sotto, non le destinazioni dei collegamenti. C'e' una prova apposta sul
caso che rovina uno `startswith` scritto senza separatore: `NOVA-vecchio` non
sta dentro `NOVA`.

Con questa il cancello della beta ha una sbarra in meno. Resta da provarlo su
una macchina che non e' questa — ma non e' piu' una voce da scrivere: e' una
voce da guardare mentre gira.

## 2 settembre 2026, sera — la promessa che nessuno aveva verificato

Terza voce. «Python 3.10, 3.11, 3.12, 3.13: l'installer dichiara 3.10+, la CI
ne prova una.»

Una versione provata su quattro dichiarate non e' una copertura parziale. Le
tre non provate sono precisamente quelle dove l'utente e' da solo: chi ha
3.12 come me non scopre mai niente, e chi ha 3.10 scopre tutto insieme, il
primo giorno, e se ne va.

La CI adesso le prova tutte e quattro, con `fail-fast: false`. Non e' un
dettaglio: fermarsi alla prima che si rompe fa arrivare la notizia «si
rompe», mentre quella utile e' «si rompe **solo** su 3.10».

### Provare quattro grammatiche con un interprete solo

Il rosso su un agente costa un giro di push e qualche minuto. Meta' di quel
lavoro si puo' fare qui, e la parte piu' insidiosa e' proprio quella che si
puo' fare qui.

`ast.parse(sorgente, feature_version=(3, 10))` fa rifiutare a Python la
sintassi arrivata dopo la 3.10. Non serve avere i quattro interpreti: la
grammatica del minimo dichiarato si prova con quello che c'e'. 128 file, tutti
leggibili come 3.10.

La libreria standard no, e li' sta l'inciampo vero: `import tomllib` **si
compila benissimo** su 3.10 e poi non parte. Sono le cose che uno usa senza
pensarci perche' sul suo PC ci sono gia': `datetime.UTC`, `StrEnum`,
`itertools.batched`, `except*`, `Path.walk`. Sedici voci cercate per nome. Non
e' un elenco completo della libreria standard e non pretende di esserlo: e'
una rete per gli inciampi comuni. Nessuna presente.

Quindi la promessa era **vera**. Ed e' il risultato meno soddisfacente e piu'
istruttivo di oggi: era vera per caso, e nessuno lo sapeva. La differenza fra
alpha e beta non e' quante cose fa un programma — e' quante di quelle che dice
di fare sono verificate.

### La prova sa dire di no

Ce n'e' due che passerebbero anche se non guardassero niente: una
`feature_version` ignorata, una regex che non compila, e restano verdi per
sempre. Allora prima di fidarsene si chiede loro di bocciare qualcosa: `type
X = int`, che e' 3.12, deve fallire; un `import tomllib` piantato apposta deve
essere trovato. E' la lezione dei percorsi ostili — una prova che passa va
guardata come una che fallisce, chiedendosi *perche'* passa — applicata alla
prova stessa mentre la si scrive, invece che tre giorni dopo.

### E una nota su dove va a finire

Nella sezione «da fare, ma dopo» c'e' scritto che con il porting in Rust
questa voce **sparisce**: senza Python sul PC dell'utente non ci sono quattro
versioni da provare. E' vero e non cambia niente oggi: la beta si spedisce con
Python, e finche' e' cosi' la riga «3.10 o superiore» dev'essere vera per
misura e non per fortuna.

## 2 settembre 2026, sera — firmare o spiegare

Quarta voce, e la prima che si chiude con una **decisione** invece che con
del codice: «SmartScreen e antivirus. Decidere se si firma o se si spiega.»

Si spiega. Non per risparmiare: una firma per un editore nuovo **non toglie
comunque** l'avviso finche' SmartScreen non gli ha costruito una
reputazione, quindi si pagherebbe qualche centinaio di euro l'anno per non
risolvere il problema. Il giorno che NOVA avra' abbastanza installazioni la
firma avra' senso, perche' allora la reputazione ci sara'. Oggi no.

Ma «spiegare» e' facile da dire e quasi sempre finisce in una riga di README
che nessuno legge nel momento sbagliato. La spiegazione vale se arriva dove
capita il fatto, e i posti erano tre.

### Uno: prima, nei README

Cosa dira' Windows e perche'. E soprattutto la cosa che l'avviso di Windows
**non** dice: l'installer confronta le impronte SHA256 pubblicate con la
release. «Non conosco l'editore» e «questo file e' diverso da quello
pubblicato» sono due affermazioni diverse, e solo la seconda e' quella che
un utente vuole davvero sapere. Windows fa la prima, l'installer fa la
seconda.

### Due: nel momento in cui succede

Questo era un difetto vero, non una mancanza di documentazione.

    if (-not (Core-Presente)) { throw "l'archivio non conteneva tutti i binari attesi" }

Frase sbagliata nel caso piu' probabile. L'archivio li conteneva tutti: e'
Windows Defender che si porta via un eseguibile nuovo e non firmato appena
compare su disco. Sono due guasti che si somigliano e si curano in modo
**opposto**: se la release e' incompleta, sul PC dell'utente non c'e' niente
da fare e va segnalato a noi; se e' l'antivirus, la release e' a posto e la
cura sta tutta sul suo PC. Dirgli quella sbagliata gli fa perdere il
pomeriggio dalla parte sbagliata.

Adesso l'installer legge l'elenco dei file **dentro** l'archivio prima di
scompattarlo. Se un binario c'era e dopo non c'e' piu', la diagnosi e'
certa, e la frase dice dove ripristinarlo e quale cartella consentire.

### Tre: il contrassegno «scaricato da Internet»

Windows lo attacca a ogni file che arriva dalla rete, e senza toglierlo
SmartScreen chiede conferma a **ogni** avvio — non la prima volta: sempre.
La schermata blu «Windows ha protetto il PC», ogni giorno, su un programma
che l'utente ha installato di sua volonta'.

Si toglie con `Unblock-File`, che e' esattamente la spunta «Annulla blocco»
nelle proprieta' del file. La cosa che rende la scelta accettabile e'
l'**ordine**: si toglie solo dopo aver confrontato le impronte. Al
contrario, si zittirebbe l'avviso di Windows su un file di cui non si sa
ancora niente — che e' precisamente il comportamento di un installer
malevolo. C'e' una prova che legge il sorgente e pretende che
«Impronte verificate» venga prima di `Unblock-File`, perche' quell'ordine e'
l'unica cosa che separa le due letture della stessa riga.

E si dice, invece di farlo di nascosto. Piu' potente e' il mezzo, piu' alti
sono i rischi; piu' alti sono i rischi, piu' si e' responsabili — e la
responsabilita' comincia dal dire cosa si e' fatto al PC di qualcun altro.

## 2 settembre 2026, notte — la memoria, e il banco che guardava la strada sbagliata

COM-15 era la voce che «pesava piu' della sua dimensione»: «Ricordati che il
mio gatto si chiama Ugo» non finiva in memoria, e il README promette una
memoria che sopravvive alle sessioni. L'avevo lasciata aperta con tre
ipotesi. Oggi l'ho chiusa, e nessuna delle tre era la risposta.

### La diagnosi vecchia era imprecisa

Il diario diceva: «tutti e due i modelli chiamano kb_search invece di
kb_note». Rimisurato pulito, Gemma a temperatura 0:

    [NO] Ricordati che il mio gatto si chiama Ugo   -> (parla)
    [ok] Il mio gatto si chiama Ugo.                -> kb_note
    [ok] Salva in memoria: il mio gatto si chiama   -> kb_note
    [ok] Che cosa sai di me?                        -> kb_search

Non chiama `kb_search`. Non chiama **niente**: risponde a parole. E sbaglia
solo l'imperativo — le altre due forme scrivono giuste. Tre su quattro. La
diagnosi vecchia aveva unito due misure diverse (Qwen e Gemma, codice di
ieri) e ne era uscita una frase piu' netta del vero.

### Ho provato a forzarlo, e l'ho peggiorato

Ipotesi economica: dirlo piu' forte. Ho rafforzato la descrizione di
`kb_note` e il prompt di sistema — «rispondere lo ricordero' senza scrivere
e' il modo piu' facile di mentire». Misurato: da 3/4 a **1/6**. Ogni caso di
memoria e' passato a «(parla)». La lingua insistente spinge il modello a
rassicurare a parole invece di agire: piu' lo imploravo di usare lo strumento,
meno lo usava. Ripristinato tutto.

Lo scrivo perche' e' contro-intuitivo e vale per la prossima volta: sul tool
calling di un modello locale piccolo, alzare la voce nel prompt e' spesso
controproducente. Il modello non ha un capo a cui obbedire; ha una
distribuzione da seguire, e il testo drammatico la sposta verso il registro
drammatico, che e' fatto di parole, non di chiamate.

### La strada che il banco non guardava

Poi mi sono ricordato che NOVA ha **due** strade verso la memoria. `kb_note`
e' la prima. La seconda e' `MemoryWriter.osserva`: un estrattore in
sottofondo che a ogni turno rilegge lo scambio e scrive da se' i fatti
durevoli. E legge il messaggio dell'**utente**, non solo la risposta.

Il banco misurava solo la prima strada — quale tool sceglie il modello in un
turno. Ma la domanda dell'utente non e' «hai chiamato lo strumento giusto?».
E' «te lo sei ricordato?». Misurato end-to-end, nel caso peggiore in cui il
modello non chiama niente:

    utente: Ricordati che il mio gatto si chiama Ugo.
    NOVA (solo parole): Certo, me lo ricordero'!
    -> vault: [il-gatto-di-gio] «Il gatto di Gio si chiama Ugo.»

    utente: Ricorda che lavoro meglio la mattina presto.
    NOVA (solo parole): Perfetto, ne terro' conto.
    -> vault: [preferenza-orario-di-lavoro] «Gio lavora meglio
               durante le prime ore del mattino.»

Il fatto arriva in memoria comunque. La promessa e' mantenuta dalla seconda
strada. E' D51 un'altra volta: un banco che confronta lo strumento scelto non
misura il risultato, e la prova giusta chiede «e' finito nel vault?».

`test_memoria_seconda_strada.py` mette al posto del modello un finto LLM e
controlla la tubatura senza accenderne uno: che `osserva` passi il messaggio
dell'utente all'estrattore, che scriva il nodo anche quando la risposta e'
solo una promessa, e che un turno che ha guardato lo schermo non finisca in
memoria. Undici prove, tutte verdi.

Resta un margine di lucidatura per dopo — far scattare `kb_note` sull'imperativo
cosi' il fatto compare *subito* invece che al giro dell'estrattore — ma non e'
la differenza fra ricordare e dimenticare. E' la differenza fra ora e fra due
secondi, e non tiene aperta la voce.

## 2 settembre 2026, notte — il cantiere riaperto: calendario e pianificazione

Chiusa la todo di quel che si poteva chiudere da soli, ho riaperto il
cantiere. Ottavo pezzo: `prossimo()` di `pianificazione.py`, cioe' la
funzione che traduce «ogni lunedi' alle 9» nell'istante in cui tocca.

Sta nel gruppo delle **decisioni**, con `nova-scala`. Non calcola qualcosa da
mostrare: decide quando NOVA fa una cosa da sola. Sbagliarlo di un giorno vuol
dire un'attivita' che non parte, o che parte in continuazione.

### Il pezzo che non era in programma

Aprendo il lavoro serviva `giorni_del_mese`. Esisteva gia' — privata, dentro
`nova-registro`, dodici righe con la regola gregoriana giusta (il 1900 non
bisestile, il 2000 si').

La strada comoda era ricopiarla. Sarebbe stata la **quarta** volta che questo
progetto si accorge di aver duplicato cio' di cui una cosa e' fatta: l'elenco
dei binari, le cartelle sincronizzate, i posti dei dati, e adesso il
calendario. Le prime tre le ho scoperte dopo che si erano gia' disallineate.
Questa l'ho vista prima, il che e' l'unica differenza che conta.

Quindi e' nato `nova-calendario`, e `nova-registro` adesso lo usa al posto
della sua copia. Alla seconda occorrenza si mette in comune, non alla quarta.

Due scelte dentro, tutte e due ereditate da com'era gia' fatto il registro:
**nessun orologio** — l'ora si passa da fuori, come `oggi` in `giorno()`,
cosi' si prova a qualunque ora — e **nessun fuso**, perche' un fuso e' una
domanda di piattaforma e sta in `nova-platform`. Qui resta la parte che non
cambia mai: quanti giorni ha febbraio, che giorno della settimana e' il tre
marzo, cosa viene dopo il 31 dicembre.

### La prova che sbagliava era la prova

`piu_giorni` ha una proprieta' che volevo verificare: andata e ritorno devono
tornare al punto di partenza. L'ho scritta, e ha fallito:

    left:  "2025-12-31T10:00:00"
    right: "2026-01-01T10:00:00"

Il primo istinto e' cercare il difetto nel riporto sui mesi. Non c'era: il
2026 **non e' bisestile**, ha 365 giorni, quindi 366 giorni indietro dal primo
gennaio 2027 sono il 31 dicembre 2025. Avevo scritto 366 per analogia con «un
anno», che e' vero solo negli anni bisestili. **A sbagliare era l'attesa, non
il codice.**

E' il caso opposto a quello solito e vale la pena tenerlo scritto: quando una
prova fallisce, la prima cosa da verificare e' che abbia ragione lei. Adesso
la prova controlla 365 e 366 separati, e in piu' lo stesso conto a partire dal
2025 — che segue un anno bisestile e quindi da' un risultato diverso di un
giorno. Se un domani qualcuno «aggiusta» il riporto, quelle tre righe insieme
gli dicono che il calendario non e' simmetrico.

### Il confronto, e cosa il confronto non vede

`test_pianificazione_rust.py` manda 7 momenti per 28 frasi — 196 casi — a
tutte e due le implementazioni e le confronta cifra per cifra. Tutte uguali.

Ma il confronto da solo non basta, ed e' D51: due implementazioni che
concordano non sono due implementazioni verificate. Se avessi copiato un
errore dal Python al Rust senza accorgermene, 196 casi su 196 sarebbero
d'accordo e nessuno direbbe niente. Quindi la prova ha anche undici
**risultati attesi calcolati sul calendario**, scritti a mano senza chiedere
niente a nessuna delle due: che il 2 settembre 2026 e' un mercoledi', che dal
28 febbraio 2024 si passa per il 29 e dal 28 febbraio 2026 no, che «ogni 30
minuti» alle 23:30 del 31 dicembre da' Capodanno. Il Rust li da' giusti, e il
Python pure.

E una proprieta' che nessuno dei due deve rompere: **il prossimo e' sempre
avanti**. Un istante nel passato farebbe partire l'attivita' subito, e poi di
nuovo, e poi di nuovo — il difetto che non si vede finche' non e' notte.

126 prove Rust verdi in tutto il workspace, 196 casi di confronto, 0
divergenze.

## 2 settembre 2026, notte — il nono pezzo: quando si molla

`nova-salita`. Chiude il gruppo delle decisioni, e come `nova-scala` decide
una cosa che si vede in bolletta e in riservatezza: **quando un compito esce
dal PC**. Salire di gradino vuol dire passarlo a un modello piu' capace, che
quasi sempre e' un modello di qualcun altro.

### Due modi di non farcela, e non si curano allo stesso modo

Il Python aveva gia' la distinzione giusta, e portandola si vede meglio.

**Sbattere contro un muro**: N chiamate di fila che falliscono. Qui si sale.

**Girare a vuoto**: la stessa `list_directory` sulla stessa cartella, otto
volte, e ogni volta con esito OK. Qui non c'e' niente da far salire — il
gradino sopra rifarebbe lo stesso giro. C'e' da far **notare**.

La seconda e' quella che fa davvero il modello locale, ed e' anche quella in
cui e' piu' facile scrivere la cosa sbagliata: bloccare la chiamata ripetuta.
Non si fa. Esce un promemoria e la decisione resta al modello — riprovare
diversamente, cercare altrove, o concludere con quello che ha. Una
ripetizione legittima non viene impedita da niente.

Tre soglie — la terza, la quinta, l'ottava — e poi silenzio. Un promemoria a
ogni giro diventa rumore, e il rumore si impara a saltare.

E un dettaglio che sembra piccolo e non lo e': gli strumenti di servizio
(`get_datetime`, `kb_stats`, `modelli`) non spezzano la catena. Se contassero,
basterebbe un `get_datetime` in mezzo per ripulire un ciclo e renderlo
invisibile — cioe' il modo piu' facile di girare a vuoto senza che nessuno lo
dica.

### Cosa ho deciso di NON portare

Gli argomenti di una chiamata arrivano al Rust **gia' resi in testo**.

La tentazione era far produrre al Rust la stessa identica stringa di
`json.dumps(args, sort_keys=True)`, per confrontarla a byte col Python.
Sarebbe stato lavoro vero — le spaziature di `json.dumps` non sono quelle di
`serde_json`, e poi c'e' `ensure_ascii`, e poi `default=str` — per far
combaciare una stringa **che non esce mai dal processo**. Serve solo a dire
«questa chiamata e' uguale alla precedente».

Quindi la serializzazione resta fuori e si confrontano le **decisioni**. E'
la stessa linea di `nova-calendario` senza fusi e di `nova-registro` senza
disco: dentro la parte che decide, fuori la parte che parla con qualcun
altro.

### La prova che il confronto non puo' fare

512 combinazioni di `serve_salire` — quattro configurazioni per tutti i
valori di fallimenti, salite e passi — tutte identiche. La catena delle
ripetizioni confrontata passo per passo su una sequenza che contiene i due
casi scomodi: gli argomenti che cambiano, e il tool trasparente in mezzo.
Zero divergenze.

Ma c'e' una prova che il confronto non potrebbe mai fare, ed e' quella sul
promemoria che resta un promemoria. Se un domani qualcuno lo trasformasse in
un veto, e lo facesse in tutte e due le implementazioni, il confronto
resterebbe verde: sarebbero d'accordo nel fare la cosa sbagliata. Quindi c'e'
un controllo che guarda il **testo che esce** e pretende che dica al modello
che la scelta e' sua, e che non contenga «non puoi», «vietato», «bloccato».
E' D51 applicata a una proprieta' di prodotto invece che a un segreto.

Un caso che ho messo apposta fra le prove Rust: `passi_prima_di_salire` a
zero deve **spegnere** la soglia, non accenderla. Con un `>=` scritto senza
pensarci, «passi >= 0» e' sempre vero e si salirebbe al primo giro — cioe' la
manopola che serve a disattivare la funzione la farebbe scattare sempre.

## 2 settembre 2026, notte — il decimo pezzo, e Python che esce da una strada

`nova-catalogo`: se un modello ha senso su questa macchina, quale variante, e
cosa dire mentre lo si fa.

E' il pezzo con il criterio d'ordine piu' limpido del cantiere, quello scritto
mesi fa e mai applicato fino in fondo: **quando** una cosa deve funzionare.
`catalogo.py` porta in testa che e' di sola libreria standard «perche' viene
eseguito dall'installatore prima che le dipendenze del progetto siano
garantite». Cioe' il primo passo dell'installazione dipende da qualcosa che
l'installazione non ha ancora fatto. In Rust quel vincolo non esiste: e' un
binario, e i binari il core li ha gia' scaricati due sezioni prima.

`install.ps1` ora chiede al binario e ripiega su Python solo per chi compila
da sorgente. La regola resta in un posto solo — l'installatore non ne ha una
copia sua, che era il punto di `_principale()` fin dall'inizio — ma non serve
piu' un interprete per applicarla.

### Le prove passavano. Il programma no.

216 verdetti confrontati col Python, testo compreso, zero divergenze. Poi ho
fatto la cosa che le prove non facevano: ho chiamato il binario **come lo
chiama l'installatore**, da PowerShell, col catalogo vero.

    {"si_scarica":false,"motivo":"questo modello legge almeno 0.0 GB
     per ogni token che scrive, e senza scheda video ..."}

«questo modello». «0.0 GB». Nessun nome, nessun numero. La famiglia non era
arrivata affatto.

Due difetti, e il secondo e' quello che conta.

**Il BOM.** `Set-Content -Encoding UTF8` su Windows PowerShell 5.1 mette tre
byte davanti al primo `{`, e serde si ferma con «expected value at line 1
column 1» — che e' vero e non aiuta nessuno. Si potrebbe dire che sbaglia chi
chiama. Ma chi chiama e' PowerShell, e questo binario esiste **per** essere
chiamato da PowerShell: incontrarlo li' e' compito suo. Lo stesso inciampo era
gia' costato tempo dalla parte Python, dove i sorgenti si leggono con
`utf-8-sig`.

**E `unwrap_or_default()`.** Questo e' il difetto vero, e l'ho scritto io
un'ora prima. Una domanda illeggibile diventava una `Famiglia` vuota; la
famiglia vuota attraversava tutta la logica senza inciampare e produceva un
verdetto **perfettamente formato**: si_scarica false, un motivo in italiano,
un suggerimento. Sembrava una risposta. Sarebbe stato un installatore che
rifiuta ogni modello, a chiunque, dando una ragione inventata — e nessuno se
ne sarebbe accorto, perche' rifiutare e' anche la risposta giusta in molti
casi veri.

E' la stessa frase che sta scritta in cima a `immagini.py` da settimane: *uno
strumento che riesce senza consegnare niente e' peggio di uno che manca,
perche' produce fiducia mal riposta.* L'avevo scritta io, e un'ora dopo ho
messo un `unwrap_or_default()` su un ingresso esterno. Saperlo non basta:
serve guardare, e guardare vuol dire eseguire la cosa nel posto dove vivra'.

Adesso una domanda illeggibile dice «non ho capito la domanda sul modello» e
la prova pretende che il motivo **non** contenga «0.0 GB» — cioe' che non
finga di aver misurato qualcosa.

### Cosa ho imparato sull'ordine delle prove

Il confronto Rust/Python era verde con il difetto dentro, perche' il confronto
manda JSON scritto da `json.dumps`: niente BOM, e sempre valido. Le prove
parlavano al binario in una lingua che l'installatore non usa.

Non e' un difetto del metodo del banco — quello trova le divergenze, e le
trova bene. E' che il banco misura la **traduzione**, e questi due difetti
stavano nel **giunto**. Per quelli serve chiamare la cosa da dove verra'
chiamata davvero, una volta, a mano. Un minuto di lavoro che ha trovato piu' di
216 casi automatici.

12 prove nuove, 216 verdetti identici, e due che l'automatismo non poteva
vedere.

## 2 settembre 2026, notte — l'undicesimo pezzo, e una funzione in un cassetto

`nova-cartelle`: se una cartella e' sincronizzata col cloud, prima che ci
finiscano dentro dodici gigabyte. Con `nova-catalogo` chiude il gruppo delle
domande che l'installatore fa **prima** che Python esista — adesso le fa un
binario tutte e due.

Il porting in se' e' stato liscio: 34 casi confrontati, testo compreso, zero
divergenze. La cosa che vale la pena scrivere e' quello che ho trovato mentre
lo facevo.

### Una funzione che nessuno chiamava

`cartelle.py` descrive tre guai della cartella sincronizzata, e dice
esplicitamente qual e' il peggiore: il modello «liberato» per far spazio, che
resta in elenco con la sua dimensione e dentro non ha piu' niente. llama.cpp
lo apre e trova zero byte. Capita **mesi dopo**, a NOVA che funzionava, il che
lo rende il piu' difficile da collegare alla sua causa.

Il rilevatore c'era: `solo_segnaposto`, quindici righe, con la sua prova. Ho
cercato chi lo chiamasse:

    ./nova/cartelle.py:113:def solo_segnaposto(...)
    ./test_percorsi_ostili.py:244: ... not cartelle.solo_segnaposto(...)
    ./test_percorsi_ostili.py:246: ... not cartelle.solo_segnaposto(...)

Solo la definizione e la sua prova. In tutto il programma, nessuno. NOVA
descriveva con precisione il guasto peggiore e **non lo guardava mai**.

Non e' un difetto di codice — il codice era giusto e passava le prove. E' un
difetto di collegamento, ed e' il tipo che le prove non trovano per
costruzione: una funzione pura, provata, corretta e mai invocata ha tutte le
prove verdi che si possono desiderare. La prova diceva «se la chiami,
risponde bene». Non diceva «la chiama qualcuno».

Adesso `segnaposto` sta in `nova-platform` — e' una domanda al filesystem, e
quelle stanno li' — e l'installatore la fa prima di accettare un modello che
l'utente indica. E c'e' una prova che legge `install.ps1` e pretende che ci
sia la chiamata: **una funzione che nessuno invoca e' come non averla**, e la
differenza non si vede finche' non serve.

### «Onedrive»

Chiamando il binario come lo chiama l'installatore — la stessa abitudine che
ieri sera ha trovato il BOM e l'`unwrap_or_default()` — e' uscito questo:

    {"servizio":"Onedrive", ...}

Il Python faceva uguale, quindi il confronto era verde. Ma il servizio si
chiama OneDrive, e — peggio — nella **stessa installazione** poteva uscire in
due modi: «OneDrive» se riconosciuto dalla variabile d'ambiente, dove il nome
e' scritto a mano, e «Onedrive» se riconosciuto dal nome della cartella, dove
passava da un `.title()`.

E' un dettaglio, e qui i dettagli di lingua sono sostanza: quel messaggio deve
convincere qualcuno a spostare una cartella. Una maiuscola sbagliata lo fa
sembrare generato invece che scritto, proprio nel punto in cui deve essere
creduto. Adesso c'e' una tabella di come si scrivono — e i tre nomi di Google
Drive («Google Drive», «My Drive», «Il mio Drive») danno tutti «Google Drive»,
che e' quello che l'utente riconosce.

### Il conto delle tre serate

Tre volte di fila, il difetto vero l'ha trovato la stessa cosa: **chiamare il
programma da dove verra' chiamato davvero**, una volta, a mano. Il BOM,
l'`unwrap_or_default()`, e adesso la maiuscola e la funzione nel cassetto.

I banchi confrontano bene le traduzioni, e le traduzioni erano tutte corrette.
Ma un banco parla al codice nella lingua del banco, e i difetti stavano nel
punto in cui il codice incontra il mondo.

## 2 settembre 2026, notte fonda — il guardiano del vault, e una lezione che non si era spostata

Volevo portare `riservatezza.py` in Rust. Prima di replicare una logica ho
fatto la cosa che le ultime tre serate mi hanno insegnato: invece di chiedergli
se era d'accordo con se stesso, gli ho dato venti segreti di forma realistica e
gli ho chiesto di giudicarli.

Ne sono passati cinque.

### Il buco che fa piu' male

    Authorization: Bearer abcdef1234567890abcdef   ->  PASSA

E' **esattamente** il caso di D51. Quella decisione dice: «due implementazioni
che concordano non sono due implementazioni verificate», ed era nata proprio
da `Bearer`, mancante sia nel Python sia nel Rust dei **guasti**. Li' era stato
trovato e chiuso. Nel guardiano del vault no. Stessa forma, stesso buco, due
moduli diversi.

Quindi la decisione andava scritta piu' larga di com'era, e adesso c'e': **una
lezione imparata in un posto non si sposta da sola.** Quando si chiude un
difetto, va cercato a mano in tutti i moduli che fanno la stessa domanda. Non
c'e' un modo automatico: le prove di ciascuno passano, perche' ciascuno prova
se stesso.

### Gli altri quattro

**`seed phrase: abandon ability able about above absent`** passava. Il
controllo sulla densita' — quello che distingue «la password e' cambiata» da
«la password e' Tramonto2026» — scarta i valori fatti di lettere, e una seed
phrase e' per costruzione sei parole del vocabolario. Ed e' la cosa che non si
puo' cambiare dopo: una seed phrase rubata svuota un portafoglio, non c'e' un
«reimposta». Ora le chiavi «a parole» (passphrase, seed phrase, parola
d'ordine) hanno una regola loro.

**`otp 903214`** e **`PIN 4829`** passavano: il separatore era obbligatorio, e
li' fra la chiave e il valore non c'e' niente.

**`parola d ordine`** senza apostrofo passava. Non e' un refuso: NOVA si fa
dettare, e whisper l'apostrofo non sempre lo mette. Una regola che vale solo
per chi scrive protegge meta' degli utenti.

**E il piu' insidioso.** In «la password del wifi e Tramonto2026»
l'espressione trovava la coppia «password ... wifi» — parola comune, nessun
allarme — e si fermava li'. Il segreto due parole piu' in la' non veniva mai
guardato. `finditer` non rimedia, perche' le corrispondenze non si
sovrappongono: la prima **consuma la chiave**. Un segreto si nascondeva
mettendogli davanti una frase innocua, che e' quello che succede da solo
quando qualcuno incolla una riga di configurazione intera. Adesso si trovano
le chiavi e si guardano tutti i candidati che seguono.

Quarantuno casi, ventitre' da rifiutare e diciotto da lasciar passare: zero
sbagliati. I falsi allarmi contano quanto i buchi — un guardiano che blocca
meta' della conversazione viene spento, e allora non protegge piu' niente.

### E poi la stessa domanda, dall'altra parte

Se la lezione e' «cercala negli altri moduli», la si applica subito.
`guasti.senza_chiavi` maschera le chiavi nei messaggi d'errore. Gli ho dato lo
stesso corpus:

    AKIA1234567890ABCDEF                    IN CHIARO
    https://utente:segreto@example.com/x    IN CHIARO
    xoxb-1234567890-abcdefghijkl            IN CHIARO
    -----BEGIN RSA PRIVATE KEY-----         IN CHIARO
    carta 4111 1111 1111 1111               IN CHIARO

Il buco simmetrico, e piu' largo. `guasti` conosceva il `Bearer` e le chiavi
`sk-` — dove la cura era arrivata — e ignorava tutto il resto, che invece il
vault rifiutava da sempre. Un errore con dentro una chiave AWS finiva nel
giornale dei guasti cosi' com'era.

La cura non e' aggiungere le voci mancanti a tutti e due: sarebbero due
elenchi da tenere allineati a mano, e si disallineerebbero di nuovo — e' gia'
successo con gli eseguibili e con le cartelle sincronizzate. La cura e'
`nova/forme_riservate.py`: **la domanda si fa in un posto solo**, e sta li' e
non dentro `guasti` o dentro `kb` perche' lo usano tutti e due e non deve
pesare — importa `re` e nient'altro.

### Il confronto che mentiva, due volte

Prima cosa: mentre verificavo il Rust ho scritto una sonda che ha stampato
«divergenze: 0 su 14». Era falso. Il banco vuole un JSON solo e io gli mandavo
righe: l'uscita era vuota, e `zip` su una lista vuota non itera. **Zero
confronti si stampano come zero divergenze.** La sonda diceva la verita' su
niente. Ora c'e' un `assert` sul numero di risposte.

Seconda cosa, e piu' seria: `test_guasti_rust.py` era **verde** mentre le due
implementazioni divergevano su sei forme. Perche' il suo corpus conteneva solo
le quattro che conoscevano tutte e due. Un confronto vale quanto le domande
che fa, e questo ne faceva quattro.

Allargato il corpus, sono usciti due difetti veri, **uno per parte**: il
Python lasciava scoperta la firma del JWT (si fermava all'ultimo punto), il
Rust non copriva i numeri di carta. Nessuno dei due era «quello giusto».
Adesso, su sedici testi, zero segreti sopravvivono da nessuna delle due parti
— che e' il metro che questo file si era dato fin dall'inizio, e che nessuno
gli aveva ancora chiesto sul serio.

### La stessa domanda, negli altri tre posti

Se la lezione e' «cercala negli altri moduli», non ci si ferma al secondo. Ho
guardato chi altro scrive su disco testo che puo' contenere un segreto.

**Il giornale delle azioni** (`azioni.jsonl`, quello che si legge con
`--registro`) non mascherava niente. E fra i suoi chiamanti c'e' questo:

    annota(f"scritto in {selettore}", dove=dove, dettagli=testo)

`testo` e' cio' che NOVA **ha digitato in un campo**. NOVA sa compilare un
modulo di accesso — e' una cosa che deve saper fare — quindi prima o poi in
`dettagli` c'e' una password, in chiaro, in un file che resta.

**I risultati versati.** Quando un risultato supera i 24.000 caratteri,
`_versa` scrive il testo **intero** in `runtime/versati/`. Uno strumento legge
file e lancia comandi: un `.env`, l'uscita di `git config`, un `curl` con
l'intestazione dentro. Il modello quel testo l'ha gia' visto nel turno; quel
file invece resta, dentro la cartella del progetto — che, come sappiamo da
D52, puo' benissimo essere sincronizzata col cloud.

Tutti e due passano ora da `forme_riservate.maschera`. E il mascheramento sta
**dentro `annota`**, non nei quindici posti che la chiamano, per la stessa
ragione per cui il vault si chiude su `upsert`: la porta e' una sola, e un
chiamante che si dimentica non e' un'ipotesi, e' una certezza.

### Il caso che il filtro per forme non poteva prendere

    azione:   "scritto in #password"
    dettagli: "Tramonto2026!"

Guardati uno per volta non sono niente: il secondo e' una parola con dentro un
anno, e nessuna forma lo riconosce. Guardati insieme sono una credenziale. Il
filtro lavorava campo per campo e non poteva collegarli.

Ora `annota` chiede anche: **l'etichetta annuncia un segreto?** Se il nome del
campo o del posto contiene «password», «pin», «token», «credenziali» e simili,
il valore non si scrive affatto — resta la riga, che dice cosa e' successo e
dove, e sparisce il contenuto, che e' l'unica parte che non serve a nessuno
per rileggere la storia.

E non si esagera nell'altro verso: «scritto in #utente» con dentro
«giovanni.rossi» resta scritto. Un nome utente non e' una credenziale, e un
registro che copre tutto e' un registro che non si legge piu'.

Il registro in Rust non ha avuto bisogno di niente: `nova-registro` legge,
cerca e racconta, non scrive righe. Quando arrivera' la parte che scrive,
chiedera' a `forme_riservate` come fanno gia' le altre tre.

**Il conto della serata**: quattro posti dove un segreto poteva restare su
disco — il vault, il giornale dei guasti, il giornale delle azioni, i
risultati versati — e uno solo dei quattro se ne stava occupando.

### Sei, non quattro

Continuando a cercare ne sono usciti altri due, e uno e' la stessa lezione per
la terza volta.

**La frase del guasto.** `spiega` finisce cosi':

    messaggio = str(e).strip()
    return premessa + (messaggio if messaggio else "...")

`str(e)` cosi' com'e'. E il messaggio di un'eccezione porta volentieri il
valore che l'ha causata: `Incorrect API key provided: sk-...`. E' il caso
**vero** da cui era nata D29 — il fornitore che rimanda indietro la chiave
dentro il proprio errore — e allora si era chiuso il corpo delle risposte
HTTP. Questo ramo, che e' quello per cui passa tutto il resto, era rimasto
aperto. Terza volta della stessa lezione, in un modulo diverso: la prima nei
guasti, la seconda nel vault, la terza qui, a due funzioni di distanza dalla
prima.

Il rimedio non e' mascherare nei rami — sono quindici e crescono, e basta che
il prossimo dimentichi. Il corpo diventa `_spiega_grezzo` e `spiega` e' il
varco: `senza_chiavi(_spiega_grezzo(...))`. Vale per i rami di oggi e per
quelli che verranno.

Nello stesso file, `registra` scriveva la **traccia** intera senza filtro:
l'unico campo grosso di quel file a non passare dal mascheratore che il file
stesso possiede.

**Il giornale d'avvio.** Tre punti — `main`, `config`, il cervello di Claude —
scrivono in `avvio.log` una riga con dentro `argv`. E `argv[:3]` con `--ask`
e' **la domanda dell'utente per intero**. L'avevo gia' vista, quel file, mesi
fa: c'era dentro una lista di calciatori lunga venti righe. Se un giorno la
domanda comincia con «ricordati che la password del wifi e'...», resta li'.

Qui non ho mascherato: ho **omesso**. Il filtro prende le forme note e le
coppie etichettate, non una parola qualunque che per l'utente e' un segreto —
`Tramonto2026` da sola non somiglia a niente. E a quel log servono i **flag**,
non il contenuto: esiste per distinguere «il cervello non e' questo» da «il
cervello e' questo ma non passa di qui», e per quella domanda `--ask` basta e
avanza. Adesso scrive `--ask <49 caratteri>`, e `--brains` per intero.

Il modo sicuro di non scrivere una cosa e' non scriverla.

### Il conto vero

Sei posti dove un segreto poteva restare su disco o arrivare all'utente:

    il vault                      cinque forme non riconosciute
    il giornale dei guasti        sette forme non mascherate
    il giornale delle azioni      niente mascherato, e ci finisce
                                  cio' che NOVA digita nei campi
    i risultati versati           niente mascherato, file che resta
    la frase del guasto           str(e) grezzo, e va anche all'utente
    il giornale d'avvio           la domanda dell'utente per intero

Uno solo dei sei se ne stava occupando, ed era anche quello che sapeva meno.
Nessuno di questi era un difetto di codice sbagliato: erano sei posti che
facevano la stessa domanda senza sapere l'uno dell'altro.

## 3 settembre 2026 — il dodicesimo pezzo, e il formato come contratto

`nova-nodi`: cos'e' un nodo della memoria e che forma ha su disco. Viene
subito dopo il guardiano scritto stanotte, e nell'ordine giusto: prima si
decide cosa **puo'** entrare in memoria, poi si costruisce la porta.

Il vault e' una cartella di `.md` apribile in Obsidian. E' una scelta che si
paga in rigidita' del formato e si riprende tutta in fiducia — l'utente puo'
leggere e correggere a mano cio' che NOVA ricorda di lui — ma vuol dire anche
che **il formato e' un contratto**. Se le due meta' scrivono il frontmatter in
due modi, la prima che rilegge il file dell'altra perde dei campi in silenzio,
e non se ne accorge nessuno finche' non manca un tag.

Quindi il banco non confronta una funzione: confronta il **giro completo** —
scrivi, rileggi, riscrivi — e lo fa anche **incrociato**. Il Python deve
rileggere il file del Rust ricavandone lo stesso nodo che ricava dal proprio,
e viceversa. E' il caso che conta davvero: due meta' che si scambiano i file.

### «Œuvre», e perche' il mio era sbagliato

Prima divergenza:

    'Œuvre'   rust='oeuvre'   python='uvre'

Il Python fa `NFKD` e butta cio' che non e' ASCII. E `Œ` (U+0152) in Unicode
**non ha nessuna decomposizione**, nemmeno di compatibilita': NFKD la lascia
com'e', e il filtro successivo la trasforma in un trattino. Quindi «uvre».

Io nella tavola l'avevo mappata su «oe», ragionando che fosse la cosa giusta
da fare. Ed e' vero che `oeuvre` e' un nome di file migliore. Ma e' **il nome
sbagliato**, perche' il nome del file non e' una preferenza estetica: e' un
contratto gia' firmato con i file che stanno nel vault adesso. Cambiarlo li
rinomina tutti, e da quel momento lo stesso nodo esiste sotto due nomi — che
e' esattamente il guaio che la tavola degli accenti esiste per evitare
(«caffe» e «caffè» devono dare lo stesso file).

Portare non e' migliorare. Se una cosa va migliorata, si migliora **dopo**, in
tutte e due le meta' insieme, con un pensiero su cosa succede ai file gia'
scritti. Non di soppiatto, dentro un porting, perche' sembrava piu' bello.

Le legature invece ci restano — `ﬁ` (U+FB01) **ha** una decomposizione di
compatibilita', quindi NFKD la scioglie in «fi» e i due concordano. La
differenza fra i due casi non e' intuibile: e' andata guardata.

### Un carattere

Seconda divergenza: la confidenza `1.0`. Rust con `{}` stampa `1`, Python con
`str(float)` stampa `1.0`. Un carattere su un file di seicento, e i due testi
non coincidono piu'.

Non e' pedanteria: quel confronto carattere per carattere e' l'unico modo di
sapere che le due meta' scrivono lo stesso file. Se avessi confrontato «i
campi rileggendoli» invece dei byte, sarebbe passato — e sarebbe rimasto li'
finche' qualcuno non avesse fatto un `diff` su un vault toccato da tutti e
due, trovandosi ogni file modificato senza motivo.

### La data si passa da fuori

`to_markdown` in Python chiama `date.today()`. In Rust `oggi` e' un argomento,
come in `nova-calendario` e `nova-pianificazione`: una funzione che legge
l'orologio non si prova due volte con lo stesso risultato, e questo banco
fallirebbe a mezzanotte. E' la terza volta che quella scelta si ripaga.

Ventiquattro titoli, otto nodi, sette frontmatter e sette liste: tutto
identico, incrociati compresi.

## 3 settembre 2026 — il tredicesimo pezzo, e la prima volta che non trovo niente

`nova-nodi::fusione`. La parte di `Vault.upsert` che non tocca il disco: cosa
succede quando NOVA impara qualcosa su un fatto che **sa gia'**.

E' il posto piu' insidioso del vault, perche' un nodo peggiorato ha lo stesso
aspetto di un nodo giusto. Se la regola sbaglia, la memoria si degrada un po'
a ogni conversazione e nessuno se ne accorge — non c'e' un errore, non c'e' un
rosso, c'e' solo che fra sei mesi NOVA sa di te qualcosa di leggermente falso.

Le regole sono tutte difetti gia' successi, e i commenti del Python li chiamano
per nome:

- un «fatto» generico **declassava una persona**. L'estrattore mette sempre un
  tipo (di fabbrica «fatto»), quindi `nuovo.tipo or vecchio.tipo` sceglieva
  sempre il nuovo: la prima annotazione su Anna la trasformava in un fatto, il
  file restava in `02-persone` e l'indice diceva `06-fatti`;
- la confidenza saliva **a ogni riformulazione**, cioe' premiava esattamente
  il caso in cui NOVA non ha imparato niente di nuovo. Adesso sale quando lo
  stesso fatto torna **identico** da una seconda osservazione: confermato, non
  ridetto con altre parole;
- un primo paragrafo piu' lungo del tetto **congelava il nodo per sempre**:
  c'era spazio per la testa e per nient'altro, quindi ogni fatto nuovo veniva
  scartato in silenzio a ogni scrittura. Adesso anche la testa ha una quota, e
  il fatto piu' recente entra sempre, tagliato se serve;
- e l'osservazione automatica non declassa cio' che ha detto l'utente: chi
  l'ha detto conta piu' di quante volte e' stato detto.

### Trentun confronti, zero divergenze

E' la prima volta nel cantiere che un pezzo passa al primo colpo. Nessun
`unwrap_or_default()`, nessun BOM, nessuna maiuscola sbagliata, nessuna attesa
mia da correggere.

Vale la pena chiedersi perche', invece di prenderlo come un buon segno e
basta. Credo siano due cose. La prima: qui non c'e' nessun **giunto** — la
funzione non incontra PowerShell, non legge un file, non parla con un
processo. Tutti i difetti delle serate scorse stavano nel punto in cui il
codice incontra il mondo, e qui quel punto non esiste. La seconda: le regole
erano gia' state pagate. Ognuna di quelle quattro e' un difetto trovato mesi
fa, capito e scritto con il suo perche' accanto. Portare del codice che
qualcuno ha gia' sbagliato una volta e corretto capendo e' facile; portare del
codice mai messo alla prova e' dove si trovano le cose.

Quindi il porting qui non ha trovato difetti: ha trovato **conferme**. E ha
lasciato in Rust, accanto a ogni regola, il difetto che l'ha generata — che e'
l'unica forma di documentazione che non invecchia, perche' racconta un fatto
invece di un'intenzione.

### Due dettagli di traduzione

`len()` in Python conta i **caratteri**; in Rust conta i byte. Con un accento
dentro, i tagli del corpo sarebbero caduti in un punto diverso — e il caso «è
per tremila caratteri» sta fra le prove apposta.

E `max((a, b), key=...)` di Python, a parita' di peso, torna **il primo**: nel
Rust va scritto `>` e non `>=`, se no a parita' di origine vincerebbe il nuovo
e il nodo cambierebbe fonte senza motivo. Un carattere, di nuovo.

## 3 settembre 2026 — «non è partita», per la seconda volta

Gio: «non è spawnato nova all'avvio del pc». Stessa frase di qualche giorno
fa, e stessa causa — che e' la parte che fa piu' male, perche' vuol dire che
la volta scorsa avevo diagnosticato e non curato.

### Cosa ho misurato

La chiave di avvio automatico c'era e puntava a un file che esiste. Lanciata a
mano **esattamente come la lancia Windows** — cartella di lavoro `C:\`,
percorso di sviluppo — NOVA partiva e restava su. Quindi il meccanismo era
sano, e il difetto stava altrove.

Ho chiesto a Windows dov'erano le finestre dell'orb:

    orb "NOVA"  visibile=True   rect  -113,1119 - 20,1215

    \\.\DISPLAY2  primario=False  {X=-1920, Y=190,  1920x1080}
    \\.\DISPLAY1  primario=True   {X=0,     Y=0,    2048x1152}

DISPLAY2 va da x=-1920 a x=0. L'orb stava a x=-113: quasi tutto sul monitor
che Gio non vede, con venti pixel che sbordavano sul principale. **NOVA era
partita.** Semplicemente compariva dove non si puo' guardare.

### Il difetto era gia' scritto, accanto alla cura sbagliata

`richiama()` — la funzione della guardia di istanza singola, quella di ATT-14
— ha in cima questo commento, scritto da me tre giorni fa:

> Uno schermo **elencato** non e' uno schermo che **si vede**: spento, in
> standby, o con l'ingresso commutato altrove resta nell'elenco identico a uno
> acceso. Quella differenza dal software non si distingue, quindi non serve un
> controllo migliore: serve una via di ritorno.

Tutto giusto. E la via di ritorno l'avevo messa **solo** in `richiama()`, cioe'
solo se l'utente fa doppio clic una seconda volta sul collegamento. All'avvio,
`ripristina()` rimetteva l'orb nel posto salvato dopo aver controllato che
quel posto fosse «su uno degli schermi che ci sono adesso» — e lo era.

E' D72 un'altra volta, a due funzioni di distanza: **una lezione imparata in
un posto non si sposta da sola**, nemmeno dentro lo stesso file, nemmeno
quando l'ho scritta io tre giorni prima.

### La regola, e perche' non e' prepotente

All'avvio si onora il posto salvato **solo se sta sul principale**. Altrimenti
l'orb torna nell'angolo in basso a destra.

Sembra una prepotenza — sposta una finestra che qualcuno aveva messo apposta
da un'altra parte — e la ragione per cui non lo e' sta tutta nel momento.
All'avvio l'utente non ha chiesto niente: ha acceso il computer. L'orb e'
l'unica cosa che dice che NOVA c'e', e se compare su uno schermo che non si
vede la conclusione non e' «sara' sull'altro monitor», e' **«non e' partita»**.

E l'accensione e' anche il momento peggiore per fidarsi dell'elenco degli
schermi, perche' un secondo monitor puo' non essersi ancora svegliato quando
l'avvio automatico fa partire il programma.

Il conto fra i due errori non e' pari: sbagliare in un verso costa una
trascinata, e chi sposta l'orb se lo ritrova li' per tutta la sessione.
Sbagliare nell'altro costa la fiducia di qualcuno che accende il PC e non
trova il programma che aveva installato.

La decisione sta in `posto_all_avvio`, che e' **pura**: prende il posto
salvato e il rettangolo del principale e torna dove posare. Cosi' si prova
senza una finestra vera, e fra le prove c'e' il caso misurato — x=-113,
y=1119 — con accanto il numero, non una descrizione.

Verificato dal vivo, lanciando come lancia Windows: l'orb si posa a
**1864,954**, angolo in basso a destra del principale.

### Due cose viste per strada

**`cli_nova()` cercava solo in `core/target/release`.** E' la cartella in cui i
binari li produce cargo, cioe' quella che esiste sulla macchina di chi
sviluppa e su nessun'altra: chi installa da una release ha i binari in `bin\`,
quindi per lui quel controllo falliva **sempre** e il pannello diceva per
sempre «il client del demone non e' compilato» — falso, e incomprensibile per
chi non ha mai compilato niente. E' lo stesso difetto che ha fatto nascere
`binari.json`. `demone.rs` cercava gia' `novad` accanto all'eseguibile; questa
riga non era stata portata dietro. Adesso guarda prima accanto a se'.

**E `nova shutdown` non ferma sempre il demone.** Due volte oggi `novad` e'
sopravvissuto allo spegnimento e la compilazione si e' rifiutata di partire —
correttamente, perche' la guardia di `build.ps1` funziona. Non l'ho inseguito
adesso, ma va guardato: uno spegnimento che non spegne e' una promessa non
mantenuta, e si scopre solo quando qualcosa d'altro si lamenta.


## 3 settembre 2026, sera — la cura giusta per la diagnosi sbagliata

Va scritto perche' e' un errore mio, ed e' del tipo peggiore: non ho sbagliato
un calcolo, ho sbagliato **a chiamare misura una deduzione**.

Stamattina, su «non e' spawnato nova all'avvio del pc», avevo misurato l'orb a
x=-113, su DISPLAY2. Da li' ho concluso che DISPLAY2 fosse uno schermo che Gio
non vede — spento, o con l'ingresso commutato — e ho cambiato la regola: **se
il posto salvato non e' sul principale, all'avvio l'orb torna nell'angolo**.

La cosa ha funzionato: verificata dal vivo, l'orb si posava a 1864,954, sullo
schermo principale. Ho scritto che era risolto.

La prima cosa che ha detto Gio dopo: «mi e' riapparso in posizione sbagliata».

DISPLAY2 lo vede benissimo. L'orb ce lo tiene **apposta**, e la mia regola
gliela spostava a ogni accensione. Avevo curato il sintomo con l'ipotesi
sbagliata, e il prezzo l'ha pagato la cosa che volevo proteggere: la sua
finestra, dove l'aveva messa lui.

### Cosa avrei dovuto fare

Chiedere. Erano due righe: «l'orb sta sul monitor di sinistra — quello lo
vedi?». La differenza fra «uno schermo che non si vede» e «uno schermo che
l'utente usa» non e' misurabile dal software — l'avevo perfino **scritto**, tre
giorni fa, nel commento di `richiama()`. Ho riletto quella frase, ci ho
costruito sopra, e non mi sono accorto che diceva anche il contrario: se dal
software non si distingue, allora non lo sa nemmeno chi scrive il software.

Ho anche provato a correggere una seconda volta senza fermarmi — regola piu'
morbida, «si onora il posto se cade su uno qualunque degli schermi attaccati»
— e nemmeno quella si comportava come mi aspettavo, perche' Tauri lavora in
pixel **fisici** mentre le misure che facevo da PowerShell erano in pixel
**logici**: su un monitor al 125% sono numeri diversi per lo stesso punto, e
ho passato tre giri a confrontare mele con pere.

A quel punto la cosa giusta non era una terza versione. Era **rimettere tutto
com'era** e chiedere.

### Cos'e' rimasto

Tutto ripristinato: `finestre.rs` torna al comportamento di prima, l'orb sta a
-141,1107 dove Gio lo tiene, e `orb.json` lo conserva.

Resta la correzione di `cli_nova()`, che non c'entrava niente con le finestre
ed era giusta: cercava il client del demone solo in `core/target/release`,
cioe' dove i binari li produce cargo — la cartella che esiste sulla macchina di
chi sviluppa e su nessun'altra. Chi installa da una release ha i binari in
`bin\`, e si sentiva dire per sempre «il client del demone non e' compilato».

E resta la domanda vera, che adesso e' di nuovo aperta e stavolta la faccio a
chi sa la risposta: **all'accensione, cosa succede davvero?** Perche' se
DISPLAY2 si vede, l'orb a x=-113 Gio lo avrebbe visto — a meno che
all'accensione quel monitor non ci sia ancora, e la finestra nasca in un posto
che nel giro di qualche secondo non esiste piu'.

### La lezione, che e' diversa da tutte le altre di questa settimana

Le altre erano «guarda il risultato, non l'accordo», «chiama la cosa da dove
verra' chiamata». Sono tutte forme di misurare meglio.

Questa e' un'altra: **ci sono domande che nessuna misura risponde**, perche' il
fatto non e' nel computer. Se lo schermo si vede o no lo sa una persona sola, e
non e' quella che scrive il codice. Trattare una deduzione come un dato
misurato e' peggio che non misurare, perche' arriva con la stessa faccia.

## 3 settembre 2026, notte — sessantacinque secondi

Il registro c'era da sempre. `runtime/guscio.log`, nella cartella del
progetto: 275 righe, una per ogni avvio dal 30 agosto. Io avevo cercato in
`%APPDATA%\NOVA\logs`, non l'avevo trovato, e avevo concluso che non ci
fosse **niente** — e da li' avevo cominciato a dedurre.

Dentro c'era la risposta, scritta da NOVA stessa, con l'ora:

    2026-09-03T08:17:15.341Z  INFO nova_shell: guscio in avvio versione="0.1.0"
    2026-09-03T08:17:15.640Z  INFO nova_shell::finestre: orb rimesso dov'era x=-104 y=1129
    2026-09-03T08:17:15.993Z  INFO nova_shell::demone: demone avviato dal guscio
    2026-09-03T08:17:15.993Z  INFO nova_shell: demone acceso all'avvio

Il fuso e' UTC+2, quindi sono le **10:17:15 locali**. Il PC si e' acceso alle
10:16:10.

**NOVA e' partita. Sessantacinque secondi dopo l'accensione.**

E non per lentezza sua: fra la prima riga e l'ultima passano **0,65 secondi**.
E' Windows che ritarda apposta i programmi della chiave `Run`, per far
comparire prima il desktop.

Per chi guarda lo schermo, un minuto di niente non e' un ritardo: e' «non e'
partita». Che e' precisamente quello che Gio ha detto, ed e' il difetto
peggiore che possa avere un programma il cui compito e' **stare li' ad
aspettarti**.

### La cura: come parte, non dove si mette

Un'attivita' pianificata con innesco «all'accesso» non passa da quel ritardo.
Non serve essere amministratori — e' un'attivita' dell'utente per l'utente — e
il disinstallatore toglie gia' le attivita' che cominciano per NOVA, quindi
quella strada era **pulita prima di essere presa**.

`install.ps1` adesso registra l'attivita' e toglie la vecchia voce in `Run`
(se restassero tutte e due, NOVA partirebbe due volte: la seconda si chiude da
sola grazie alla guardia di istanza singola, ma e' comunque un processo
avviato per niente). Resta un ripiego sulla chiave `Run` per le installazioni
dove una policy ha disattivato l'Utilita' di pianificazione — e in quel caso
lo **dice**, invece di lasciar credere che sia tutto uguale.

### Cosa mi porto via, che e' piu' importante della cura

Stamattina, sulla stessa domanda, avevo dedotto che un monitor fosse spento e
avevo cambiato il comportamento delle finestre. Sbagliato, ritirato in serata.

La differenza fra le due giornate non e' che la seconda volta ho ragionato
meglio. E' che la seconda volta **ho trovato il file**.

Avevo perfino scritto io, tre giorni fa, il commento in cima ad
`avvia_registro()`:

> Ed e' esattamente li' che serve leggerlo — quando NOVA parte da sola
> all'accensione del PC e qualcosa non va, non c'e' nessuno a guardare uno
> schermo. Un avvio che fallisce in silenzio e' un avvio che non si puo'
> riparare.

Il registro l'avevo messo apposta per questa esatta domanda, e poi ho passato
mezza giornata a dedurre invece di aprirlo. **Cercare in un posto e non
trovare non e' «non c'e'»**: e' «non c'e' li'». La distanza fra le due frasi
e' una regola sbagliata, una finestra spostata a un utente che la teneva dove
voleva lui, e due commit da ritirare.

Quando qualcosa non torna, la prima domanda non e' «cosa sara' successo». E'
**«chi lo ha scritto da qualche parte?»** — e nel dubbio, chiederlo al
programma prima che a se stessi.

---

## 3 settembre 2026 — Dove vive un nodo, e un file che ho cancellato io

Quattordicesimo pezzo del cantiere: `nova-nodi::posto`. La cartella per tipo,
il percorso relativo, e lo slug che non calpesta un nodo incompatibile.

### La regola che tiene insieme la memoria

Il nome del file porta il tipo davanti: `persona-anna`, non `anna`. La ragione
e' che due cose diverse possono chiamarsi uguale — la persona Anna e il
progetto Anna sono due nodi — e senza prefisso il secondo scriverebbe sopra il
primo.

Poi c'e' la parte delicata. Se anche col prefisso il posto e' occupato, si
aggiunge un numero **solo se il tipo e' incompatibile**. Incompatibile, non
«diverso»: un fatto e una persona convivono nello stesso nodo, e il fatto
confluisce nella persona. E' esattamente cio' che deve succedere quando NOVA
impara qualcosa di nuovo su Anna.

Se li' ci fosse un `!=`, ogni annotazione automatica creerebbe
`persona-anna-2`, `persona-anna-3`, e la memoria si sbriciolerebbe in copie
che non si parlano. Nessun errore, nessun log: il file viene scritto lo
stesso. Percio' il banco, oltre a chiedere «le due meta' sono d'accordo?»,
chiede in chiaro «un fatto su Anna finisce dentro Anna?».

Trentacinque confronti, zero divergenze. Le due meta' vanno d'accordo perche'
la regola, in Python, era gia' scritta bene.

### L'unico difetto trovato, e stava nel banco

Il banco distingue le domande con un campo chiamato `tipo`. La domanda nuova
aveva bisogno del **tipo del nodo**, e il nome ovvio era di nuovo `tipo`. Due
campi con lo stesso nome: serde non protesta, sceglie, e il confronto avviene
su una domanda diversa da quella che credevo di aver fatto. Adesso si chiama
`tipo_nodo`, con il commento che dice perche'.

### E poi ho cancellato un file di prova

Volevo aggiungere in coda a `test_nodi_rust.py` la sezione nuova. Ho scritto
`open(p, "w", newline="\\n")` — con la sequenza sbagliata per l'argomento.
Python solleva `ValueError: illegal newline value`, e sembra un errore
innocuo: la scrittura non e' avvenuta.

Non e' innocuo. Il file viene **aperto in scrittura prima** che l'argomento
venga validato, e aprire in scrittura tronca. L'eccezione e' arrivata a
sedicimila caratteri gia' persi. Me ne sono accorto solo perche' il passo
successivo non trovava piu' niente da cercare dentro.

Recuperato da git in dieci secondi, perche' era committato. Se fosse stato il
lavoro dell'ultima ora, no.

La regola che mi porto via: **si scrive su un file temporaneo e poi si
sposta**. Un `os.replace` o riesce del tutto o non fa niente; una `open(...,
"w")` che fallisce puo' aver gia' distrutto il contenuto. Vale ancora di piu'
per NOVA che per me, perche' NOVA scrive nei file dell'utente — e la stessa
identica trappola, un giorno, sarebbe una nota di Obsidian invece che un mio
test.

C'e' anche una seconda lezione, piu' scomoda. Sul disco dell'utente `rm` non
mi e' permesso, ed e' una protezione che ho sempre trovato giusta. Ma la
scrittura si', e una scrittura sbagliata cancella lo stesso. Il divieto sulla
cancellazione non e' una rete: e' un solo filo.

---

## 3 settembre 2026, sera — Duemilaseicento megabyte che non c'erano

`test_schede.py` falliva. Non sotto carico, non a intermittenza: da solo, con
un numero.

    DXGI 15341 MiB, nvidia-smi 12699 MiB, scarto +2643
    [NO ] lo scarto sta dentro la riserva (900 MiB + 4%)  riserva 1407

Il commento sopra quella riga l'avevo scritto io giorni fa, e diceva gia'
tutto: «DXGI e' il piu' ottimista dei due, ed e' la direzione pericolosa: si
sopravvaluta e si mettono troppi layer. Il margine deve coprire lo scarto, o
la riserva e' una cifra scritta a caso.»

Era una cifra scritta a caso. Non perche' fosse sbagliata: perche' era **una
cifra**, e lo scarto non e' una costante.

### Perche' oggi e non ieri

Sul PC girava League of Legends, piu' trenta finestre fra Edge, Discord e il
resto. `nvidia-smi` diceva 3.411 MiB occupati; DXGI ne vedeva circa mille.

Il budget di DXGI non e' «quanto e' libero»: e' **«quanto il sistema sarebbe
disposto a darti»**, contando di poter sfrattare chi non sta disegnando
adesso. E' una risposta onesta a una domanda diversa dalla mia.

Lo scarto quindi non scala con la scheda — scala con **quanto stanno usando
gli altri**. Una riserva fissa non puo' coprirlo per costruzione: il giorno
che uno apre un gioco, la riserva e' vecchia.

### Cosa costava davvero

Non un numero storto in un log. Ho chiesto al codice vero, col modello
configurato (Qwen3.8-27B Q4_K_M, 15,66 GB):

    15341 MiB liberi -> 55 strati
    12699 MiB liberi -> 44 strati

Undici strati di troppo, circa due gigabyte e mezzo che sulla scheda non ci
stanno. E non fallisce: il driver li mette in memoria condivisa, e il modello
continua a rispondere — dieci volte piu' piano. E' esattamente il guasto per
cui `gpu.rs` esiste, arrivato dalla porta di servizio.

### La cura, e perche' non e' un ritorno a nvidia-smi

DXGI resta la risposta per tutti. Dove c'e' `nvml.dll` — che e' una DLL del
driver, non un programma da lanciare e di cui leggere il testo — si prende il
**minore** dei due numeri.

Il rifiuto di `nvidia-smi`, scritto in cima al modulo, era verso un eseguibile
esterno che su una Radeon non esiste e fa tornare zero: chi aveva una scheda
AMD non la usava e non gli veniva detto. Qui non torna niente di quello. NVML
non e' la fonte: e' un secondo parere che puo' solo abbassare, e solo dove
c'e'. Il tetto sulla memoria dedicata resta, perche' e' quello che impedisce
di credere all'integrata che dichiara quindici gigabyte prendendoli in
prestito dalla RAM.

Misurato subito dopo: `nova-schede` dice 12.724, `nvidia-smi` 12.725. Un MiB
di arrotondamento.

Due limiti, scritti nel codice invece che scoperti dopo. Con **due** schede
NVIDIA non si corregge niente: il numero e' di una delle due e non si sa
quale, e accoppiarle vorrebbe dire attraversare la struttura PCI di NVML, che
ha dentro due buffer di caratteri a dimensione fissa — sbagliarne uno di un
byte vuol dire farsi scrivere nello stack dal driver. E la DLL, una volta
caricata, resta: scaricare una libreria del driver che puo' aver lasciato
thread dietro di se' e' il genere di pulizia che costa un crash.

### Il giro dei posti che fanno la stessa domanda (D72)

- `nova/runtime.py` chiede al binario e tiene `nvidia-smi` come ripiego. Il
  ripiego chiede `memory.free`, cioe' **era gia' piu' onesto del primo**.
- `install.ps1` chiede `memory.total`: quanta scheda c'e', per scegliere che
  modello scaricare. Domanda diversa, non tocca.
- Il ramo Linux legge da sysfs, che il totale lo da' e il libero no. Resta
  come sta: non ho una macchina per provarlo, e indovinare qui e' come
  indovinare un monitor spento.

### Una conferma arrivata da sola

A fine giornata la prova sulla scheda e' tornata verde senza che toccassi
niente:

    DXGI 15341 MiB, nvidia-smi 14855 MiB, scarto +486
    [ok ] lo scarto sta dentro la riserva

Il gioco era stato chiuso. Lo scarto e' passato da 2.643 a 486, cioe' e'
rientrato nella riserva esattamente come il giorno in cui l'avevo dichiarata
adeguata — a macchina scarica.

Non c'e' misura piu' netta di questa: la riserva non era sbagliata di poco,
era **misurata nella condizione sbagliata**. Se avessi guardato solo oggi
pomeriggio, o solo stasera, avrei concluso due cose opposte, e tutte e due con
un numero in mano.

### Quello che resta aperto, e non decido io

Il test **continua a fallire sul PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X)**, ed e' giusto cosi'. Legge
`bin\\nova-schede.exe`, cioe' la copia *installata*, che viene da una release
firmata e verificata con SHA256 — non da `core\\target`. La correzione e' nel
sorgente; arrivera' li' col prossimo pacchetto, o subito se Gio vuole che gli
aggiorni i binari installati a mano. Sovrascrivere di nascosto dei file di cui
l'installatore controlla l'impronta e' un modo di rompere le cose che poi non
si capiscono piu'.

---

## 3 settembre 2026, notte — La stessa domanda, due ricordi diversi

Stavo per portare in Rust il retrieval — BM25, la fusione RRF, l'espansione
sul grafo. Prima di scrivere una riga ho riletto il Python per capire cosa
avrei dovuto far combaciare, e mi sono fermato su tre righe che sembrano
identiche:

    ordinati = sorted(punteggi.items(), key=lambda kv: kv[1], reverse=True)
    candidati.sort(key=lambda kv: kv[1], reverse=True)
    hits.sort(key=lambda h: h.score, reverse=True)

Tre ordinamenti **stabili**: a parita' di punteggio vince chi e' arrivato
prima. E allora la domanda diventa: chi e' arrivato prima?

L'ordine risale a `set(tokenizza(query))` e a `postings[t]`, che sono due
insiemi di stringhe. Python randomizza l'hash delle stringhe **a ogni
processo**. Quindi i pari merito venivano ordinati in un modo diverso a ogni
avvio di NOVA.

### Non e' teoria: e' il vault di Gio

Ho preso il vocabolario vero dei 139 nodi, ho costruito 444 domande con le
sue parole e le ho fatte in due processi diversi:

    domande diverse fra due processi: 11 su 444
      di cui cambia proprio CHI viene ricordato: 3

Una delle tre e' **«progetto»**. Cioe' la domanda piu' naturale che si possa
fare a questa memoria.

    A: [...] progetto-restauratore, progetto-unrealagent, progetto-passaporti
    B: [...] progetto-restauratore, progetto-passaporti,  progetto-chess-ai

Stesso vault, stessa domanda, stesso codice, un secondo di distanza. Un
progetto entra nel contesto e l'altro no, e nessuno dei due e' sbagliato:
sono a pari merito. Semplicemente il taglio a `top_k` butta via l'ultimo, e
chi sia l'ultimo lo decideva il seme dell'hash.

### La cura, che e' una virgola

A parita' di punteggio decide lo **slug**. Tre chiavi di ordinamento da
`score` a `(-score, slug)`. Zero divergenze su 444 domande, dopo.

Lo slug e' un criterio arbitrario, e lo dico apertamente: a parita' esatta
qualcuno deve vincere. E' arbitrario ma **stabile e leggibile** — chi apre
l'audit capisce perche' quel nodo e' entrato.

Resta una domanda che non tocca a me: a parita' di punteggio, non sarebbe
meglio ricordare il nodo **piu' recente**? I nodi crescono per accodamento, e
uno toccato ieri e' quasi sempre piu' vivo di uno fermo da mesi. Ma quella non
e' una correzione, e' una scelta su come deve ricordare NOVA, e la lascio a
Gio. Quello che ho corretto e' solo che la stessa domanda dia la stessa
risposta.

### La prova che non si poteva scrivere da dentro

Questo difetto **non si vede da un processo solo**: l'ordine dei pari merito
e' fisso per tutta la vita del processo. Una prova normale sarebbe passata col
difetto dentro, felice.

Percio' la prova ne apre quattro, con quattro `PYTHONHASHSEED` diversi, e
confronta le classifiche. Ho rimesso il difetto per vederla fallire — quattro
classifiche diverse su quattro semi — e poi l'ho tolto. Una prova che non ho
visto fallire non e' una prova, e' una decorazione.

C'e' anche una lezione sul cantiere. Questo non l'ha trovato il banco: il
banco confronta due implementazioni, e qui l'implementazione era una sola. **L'ha
trovato il doverla spiegare a un linguaggio che non ha i dizionari ordinati.**
Rust mi avrebbe costretto a scegliere un ordine esplicito, e la domanda «quale
ordine?» non ha risposta finche' non ci si accorge che in Python non ce n'era
nessuno.

---

## 3 settembre 2026, tarda notte — Ho scritto un pezzo che c'era gia'

Ho passato la sera a scrivere `nova-ricerca`: BM25, fusione RRF, taglio del
corpo. Banco, sedici confronti, verdi al primo colpo — 120 dei quali sulle
domande vere del vault, punteggi confrontati fino al miliardesimo.

Poi la suite completa ha segnalato `test_memoria_rust.py` rosso, e la ragione
era piu' semplice e piu' brutta di qualunque bug: **quel codice esisteva
gia'**. `nova-memoria` — il secondo pezzo del cantiere, scritto settimane fa —
e' esattamente BM25 piu' la fusione.

Avevo guardato il Python per capire cosa restasse da portare. Non ho guardato
il Rust. In un progetto la cui unica ragione e' avere **una** risposta in
**un** posto, avevo appena scritto la seconda — e ci sarei riuscito, se la
suite non avesse avuto una prova che le confrontava tutte e due col Python.

E' D88 in un vestito nuovo. La', avevo cercato un file in una cartella, non
l'avevo trovato, e avevo concluso «non c'e'». Qui non ho proprio cercato:
sapevo cosa mancava al Python e ho dato per scontato di sapere cosa c'era nel
Rust. Prima di scrivere un pezzo nuovo, la domanda non e' «cosa manca la'»,
e' **«cosa c'e' gia' qui»**.

### Cosa ho tenuto

`nova-ricerca` cancellato. Dentro `nova-memoria` e' finito quello che
aggiungeva davvero, ed era parecchio:

- Le mappe da `HashMap`/`HashSet` a `BTreeMap`/`BTreeSet`. Non e' pignoleria:
  la somma dei contributi BM25 e' in virgola mobile e non e' associativa, e
  scorrere in ordine di tabella hash vuol dire sommarli in ordine diverso.
- Lo **spareggio per slug dentro `rrf`**, che e' il difetto vero della
  giornata (D94).
- Il taglio testa-e-coda del corpo, che nel Rust non c'era.
- Il banco piu' largo: 45 confronti invece di 35, con dentro le 120 domande
  del vault vero.

### La riga che nascondeva il difetto

Il banco di `nova-memoria` aveva questo commento, scritto da me settimane fa:

> Punteggio decrescente, poi slug: senza il secondo criterio due nodi a pari
> merito uscirebbero in ordine di tabella hash, che cambia a ogni esecuzione
> e renderebbe il confronto una lotteria.

Avevo visto il problema. L'avevo risolto **nel banco**, riordinando in uscita,
invece che nella libreria. Il confronto tornava pulito e la lotteria restava
esattamente dov'era, dentro il codice che va in produzione.

E' un modo di sbagliare che non sembra sbagliato mentre lo si fa: la prova
diventa verde, e diventa verde per la ragione giusta — quel riordino *serve*,
perche' un banco non deve dipendere dall'ordine di cio' che prova. Solo che
avevo sistemato il termometro e non la febbre.


### Due cose imparate prima di accorgermene

Le ho imparate mentre chiudevo il pezzo sbagliato, e valgono lo stesso.

#### Una prova verde non l'ho creduta, e ho fatto bene a non crederle

Sedici su sedici al primo colpo. Ma il banco dei guasti, giorni fa, era verde
mentre le due meta' divergevano su sei forme: il corpus conteneva solo cio'
che sapevano tutte e due.

Percio' ho rotto il Rust apposta, col difetto piu' plausibile che ci sia qui —
lo spazio in coda alla ripetizione dei tag, che in Python e' documentato come
un errore gia' fatto: senza, l'ultimo tag della prima copia si fonde col primo
della seconda in un termine inesistente (`betaalfa`).

Cinque controlli su sedici sono diventati rossi, e uno diceva questo:

    'progetto': [..., idea-progetto-compact-come-catalogo, ...]
        vs      [..., progetto-sluted-015, ...]

Un carattere di differenza in una funzione che costruisce un testo, e la
memoria ricorda un altro progetto. Adesso so che il banco misura qualcosa.

#### La copia che ha mentito

Rimesso a posto il file e ricostruito, il banco falliva ancora. Cargo aveva
detto «Finished in 0.15s»: non aveva ricompilato niente.

`Copy-Item` in PowerShell **conserva la data di modifica dell'originale**.
Cargo decide cosa ricompilare guardando le date. Il sorgente era giusto, il
binario era ancora quello rotto, e la prova stava misurando un programma che
non esisteva piu' da nessuna parte.

E' la stessa famiglia di D88 — «cercare in un posto e non trovare non e' non
c'e'» — in versione peggiore: qui avevo guardato nel posto giusto e mi ero
fidato di una risposta vecchia. Se non avessi avuto in mano un risultato che
*mi aspettavo diverso*, avrei concluso che il ripristino non aveva funzionato
e sarei andato a cercare il guasto nel codice.

La regola: un binario ricostruito che si comporta come prima non e' un
mistero, e' un binario che non e' stato ricostruito. Guardare la riga di
cargo prima di guardare il proprio codice.

---

## 4 settembre 2026 — A parita' vince la freschezza

Gio ha deciso la domanda che avevo lasciato aperta: a parita' esatta di
punteggio, ricorda il nodo **piu' fresco**.

E' la scelta giusta e vale la pena scrivere perche'. I nodi di questa memoria
crescono per accodamento: NOVA impara qualcosa su Anna e lo aggiunge al nodo
di Anna. Un nodo toccato ieri e' quindi quasi sempre piu' vivo di uno fermo da
mesi — non piu' importante, piu' **attuale**. E fra due ricordi ugualmente
pertinenti, l'attualita' e' l'unica cosa che li distingua davvero. Lo slug era
stabile e leggibile, ma non voleva dire niente.

### Dove va messo, che non e' dove sembra

Non nell'ordinamento finale. L'RRF trasforma la **posizione** in punteggio:
due nodi a pari merito escono di li' con punteggi gia' diversi, e un criterio
applicato piu' a valle non troverebbe piu' nessun pareggio da sciogliere.
Sarebbe stata una regola scritta, ricordata nella documentazione, e mai
eseguita.

Percio' lo spareggio sta in una funzione sola — `in_ordine` — che decide
punteggio, poi data, poi slug, e che viene chiamata in tutti e tre i punti in
cui il recupero mette qualcosa in fila. Prima erano tre `sort` scritti a mano
in tre posti, ed e' esattamente cosi' che una regola si applica in due punti
su tre senza che nessuno se ne accorga (D72).

### Un limite che e' meglio dire

`aggiornato` ha la granularita' del **giorno**, non dell'ora. Nello stesso
giorno il pareggio resta intatto, e li' decide ancora lo slug. Con
quarantacinque nodi seminati tutti il 21 agosto, vuol dire che fra loro la
freschezza non dirime niente. Non l'ho cambiato: mettere l'ora dentro
`aggiornato` vuol dire cambiare il frontmatter di ogni file del vault, che e'
un contratto con i file che ci stanno adesso — la stessa ragione per cui non
ho allargato l'insieme delle lettere accentate (D96).

### Misurato, non dedotto

Sul vault vero cambia in tre domande su quattro di quelle che erano instabili
ieri:

    'progetto'  slug: ... progetto-chess-ai, progetto-passaporti
                data: ... progetto-passaporti, progetto-chess-ai

`progetto-passaporti` e' stato toccato piu' di recente, ed e' quello che entra
nel contesto. Prima ci entrava chi veniva prima in ordine alfabetico; prima
ancora, chi capitava.

---

## 4 settembre 2026 — CANT-1, e una lezione mia trovata addosso all'utente

Fatta la lista del cantiere — otto pezzi, sigla `CANT-`, ordinati per quanto
ciascuno avvicina il momento in cui sul PC non serve piu' Python — e aperto il
primo: il vault su disco.

Non ho scritto una riga di Rust per le prime due ore, e sono state le due ore
piu' utili.

### La lezione di stamattina, addosso alle note di Gio

Leggendo `Vault.upsert` per capire cosa dovevo portare, ho trovato questo:

    percorso.write_text(node.to_markdown(), encoding="utf-8")

E' **esattamente** il difetto che stamattina mi ero fatto addosso da solo
(D90): aprire in scrittura tronca, e fra il tronca e lo scrivi c'e' una
finestra in cui il file esiste ed e' vuoto. Io ci avevo perso sedicimila
caratteri di un mio file di prova, ripresi da git in dieci secondi.

Qui non e' un mio file di prova. E' **la memoria di chi usa NOVA**, e ci passa
`MemoryWriter` da un thread di sfondo dopo quasi ogni scambio. Una chiusura a
meta', un errore, il PC spento nel momento sbagliato, e resta una nota vuota —
che alla ricerca dopo c'e' ancora, ma non dice piu' niente. Nessun errore da
nessuna parte. E se qualcuno se ne accorgesse, penserebbe di aver perso la
nota chissa' quando.

Stamattina avevo scritto nel diario che «il divieto sulla cancellazione non e'
una rete: e' un solo filo», perche' sul disco dell'utente `rm` non mi e'
permesso ma la scrittura si'. L'avevo scritto come una riflessione. Era una
segnalazione, e non l'ho seguita fino in fondo lo stesso giorno.

### Il giro dei posti (D72), che stavolta era lungo

`ricette.salva` scriveva **gia'** di fianco e poi rinominava, col commento
giusto:

> un'interruzione a meta' lascerebbe un JSON troncato, cioe' tutte le
> procedure perse insieme.

Lo faceva solo lui. `pianificazione._salva` salva la stessa forma di archivio
— tutti i promemoria in un file solo — e scriveva dritto. E cosi' il vault,
gli strumenti file, l'harness, la configurazione (che puo' contenere una
chiave API).

Adesso c'e' `nova/scrittura.py`, e chi scrive un file che conta chiama quello:
temporaneo di fianco, `fsync`, `os.replace`. Il temporaneo finisce per
`.parte-<pid>`, quindi non e' un `.md` e chi legge il vault non lo vede
nemmeno mentre esiste — una regola che c'era gia' e che non ho dovuto
aggiungere.

La prova non immagina l'interruzione: **la esegue**. Fallisce apposta a meta'
del versamento e guarda cosa e' rimasto sul disco. E nello stesso file
dimostra che il modo vecchio la nota la perdeva davvero — ventuno caratteri
rimasti su sessantasei. Una prova che non ho visto fallire non e' una prova.

### Poi il Rust: il disco dietro un tratto

`nova-nodi::deposito`. La parte difficile non e' leggere un file: e' la
macchina a stati che decide chi ricaricare, chi dimenticare, e cosa fare
quando due file con lo stesso nome in due cartelle si contendono uno slug.

Quella macchina si prova con un **disco finto**, in memoria: undici casi in un
millisecondo, ripetibili. Con un disco vero se ne proverebbero tre e si
spererebbe. E il banco fa la cosa che rende onesto il disco finto: gira lo
stesso scenario due volte, il Python su una cartella vera e il Rust sulla
finta, e pretende che dicano la stessa cosa.

Il caso che tengo piu' caro e' questo: due `doppio.md` in due cartelle, poi
uno sparisce. Il superstite deve **tornare visibile** — altrimenti chi aveva
perso la contesa resta invisibile pur essendo rimasto l'unico, ed e' di nuovo
un nodo che sparisce senza che nessuno lo dica.

E l'identita' di un file, qui, e' il percorso relativo normalizzato: niente
`resolve()`. Il Python lo chiama ancora, ed e' proprio cio' che D56 dice di
non fare — la domanda e' «e' questo file, dentro questa cartella?», e a quella
si risponde coi nomi.

### Il banco ha trovato un difetto di settimane fa

Undici scenari su dodici combaciavano. Il dodicesimo, un file scritto a mano
senza frontmatter:

    rust:   'Progetto Nova'
    python: 'Progetto nova'

`capitalize()` di Python fa **due** cose — alza la prima lettera e abbassa
tutte le altre — e il Rust non ne faceva nessuna. Il difetto stava li' da
settimane, in `da_markdown`, che e' il dodicesimo pezzo del cantiere.

Perche' il banco dei nodi non l'aveva visto: ogni nodo del suo corpus aveva
gia' un `title:` nel frontmatter, e in quel ramo non entrava nessuno. E' la
terza volta che incontro questa forma — il banco dei guasti verde mentre le
due meta' divergevano su sei forme, il banco della memoria che nascondeva il
disordine riordinando in uscita, e adesso questo. **Un banco prova solo le
strade che il suo corpus percorre**, e le strade che non percorre non sono
«coperte per simmetria»: sono scoperte.

E c'era di peggio. Una prova diceva:

    controlla("un nodo senza titolo prende il nome dal file",
              ... ["title"] == "il mio nodo")

Quella stringa non l'aveva detta il Python: era **quello che il Rust faceva**.
L'avevo scritta io, in una sezione intitolata «le cose che devono essere vere
comunque», e aveva certificato come regola del formato il difetto di una delle
due meta'. Adesso il titolo di ripiego si chiede al Python, su cinque nomi
diversi. Una prova che confronta un'implementazione con se stessa non prova
niente, e in piu' **difende** cio' che dovrebbe scoprire.

---

## 4 settembre 2026, sera — CANT-1: la porta del vault, e una prova che passava per coincidenza

Seconda meta' di CANT-1: scrivere. `Deposito::salva` e' l'unica porta da cui
si entra in memoria, e fa nell'ordine le stesse cose del Python — chiede al
guardiano, cerca chi c'e' gia' per slug e poi per somiglianza, rilegge dal
disco perche' l'utente potrebbe averlo appena corretto in Obsidian, controlla
i tipi, fonde, e scrive dove il file gia' sta.

Undici scenari, confrontati **file per file, contenuto compreso**, con il
Python su una cartella vera e il Rust sul disco finto. Zero divergenze.

### Due tratti invece di una funzione

`DiscoScrivibile` esiste separato da `Disco` per una ragione sola: mettere
nel contratto che **la scrittura non puo' restare a meta'**. Non e' un
dettaglio di chi implementa, e' la lezione di stamattina scritta dove non si
puo' dimenticare.

`Guardiano` e' un tratto e non una funzione perche' `salva` deve
*chiederglielo*. In Python il controllo sui segreti sta dentro `upsert` per lo
stesso motivo: e' l'unica porta, ci passano l'apprendimento automatico, le
note a mano e il seeding, e chiudere una porta sola vuol dire chiuderla
davvero. Se il controllo stesse nel giudizio di chi chiama, basterebbe un
chiamante distratto.

Il guardiano vero non e' ancora portato — e' un pezzo suo, tutto espressioni
regolari, e **e' la cosa che meno di tutte va fatta a meta'**: un guardiano
che si dimentica una forma e' peggio di nessun guardiano, perche' da' l'idea
di proteggere. Intanto il tratto c'e', e chi chiama deve passargliene uno.

### `dict.fromkeys` non e' `sort`

Rinominando gli archi dopo una fusione avevo scritto `sort()` e `dedup()`. Il
Python usa `dict.fromkeys`, che toglie i doppioni **conservando l'ordine**.

Sembra la stessa cosa e non lo e': l'ordine delle relazioni e' quello in cui
sono nate, sta scritto nel frontmatter, e riordinarlo alfabeticamente
riscriverebbe il file di ogni nodo collegato con una modifica che nessuno ha
chiesto — che l'utente si vedrebbe comparire in Obsidian come se qualcuno gli
avesse toccato le note. L'ho corretto leggendo il Python, non aspettando il
banco.

### La prova che passava per coincidenza

`to_markdown` legge l'orologio, e la data finisce nel frontmatter. Nel banco
avevo fissato la data a `2026-09-04` e bloccato l'orologio del Python. Tutto
verde.

Poi mi sono accorto che **oggi e' il 2026-09-04**. Il confronto sarebbe
passato identico anche se il blocco dell'orologio non avesse funzionato per
niente, e me ne sarei accorto domani — o mai, se domani avessi guardato altro.

L'ho verificato spostando la data al 2020, ed e' andato bene: il blocco
funziona. Ma la lezione non e' «funzionava»: e' che per venti minuti ho avuto
in mano una prova verde che non sapevo cosa stesse provando. La data ora e'
lontana da oggi apposta, col commento che dice perche'.

E' la stessa forma di D104 — un banco prova solo le strade che il suo corpus
percorre — con una variante peggiore: qui la strada la percorreva, ma il
valore atteso e quello reale coincidevano per un motivo che non c'entrava
niente col codice.

### Il banco discrimina

Verificato rompendo il Rust apposta, col difetto che il commento del Python
descrive per nome: tolto il controllo sui tipi dal ramo diretto.

    rust:   ['02-persone/marco.md']
    python: ['02-persone/marco.md', '03-progetti/progetto-marco.md']

La persona Marco e il progetto Marco nello stesso file, con un tipo solo e
nella cartella sbagliata. Il banco l'ha visto.

---

## 4 settembre 2026, notte — CANT-1 chiuso

Il vault, tutto: leggere, accorgersi dei cambiamenti, scrivere, archiviare,
riattivare, contare, generare l'indice, tenere il registro. Il disco vero
dietro il tratto, e il guardiano dei segreti attaccato.

Quattro cose che valeva la pena fare in un modo invece che in un altro.

### Il guardiano: una lista sola, due mani diverse

Il pezzo che avevo lasciato per ultimo apposta, perche' e' quello che meno di
tutti va fatto a meta'.

`chiavi` maschera i segreti nei messaggi d'errore, il guardiano impedisce che
entrino in memoria. Sembra la stessa domanda, e **le forme sono le stesse** —
per questo stanno in un elenco solo, che e' tutta la lezione di D73. Ma il
costo dello sbaglio no:

- coprire di troppo in un registro costa una parola illeggibile;
- rifiutare di troppo costa **un ricordo che NOVA non avra' mai**, e l'utente
  non capisce nemmeno perche'.

Quindi la stessa tabella porta due soglie: si maschera con la mano larga —
otto caratteri dopo il prefisso, per tutti — e si rifiuta con la mano ferma,
la soglia vera del fornitore: sedici per una chiave OpenAI, venti per un token
GitHub, dieci per uno Slack. Prima era un numero solo per tutti e due gli usi,
e andava bene solo perche' nessuno lo usava per rifiutare.

Il banco non chiede «siete d'accordo?» — su questo le due meta' si erano gia'
trovate d'accordo nello sbagliare (D51). Chiede due cose:

    e' rimasto fuori qualcosa che doveva essere rifiutato?
    e' stato rifiutato qualcosa che NOVA doveva poter ricordare?

Venti forme che devono essere fermate, dieci ricordi legittimi che devono
passare, da tutte e due le parti. E una terza domanda: che il rifiuto non
ripeta mai cio' che ha rifiutato, perche' finisce in un registro.

Verificato rompendo il Rust: tolta la scansione «chiave poi valore», sei casi
su venti passano — password, pin, bearer, parola d'ordine. Il banco l'ha
visto.

### Il guardiano attaccato, non solo disponibile

`Guardiano` e' un tratto perche' `salva` deve chiederglielo. Ma un tratto con
nessuna implementazione vera e' una promessa: c'e' una prova che verifica che
il guardiano **vero** sia attaccato al vault — rifiuta una password e lascia
passare «Gio lavora meglio la mattina presto». Senza quella, la porta poteva
restare aperta sembrando chiusa.

### Gli orfani in ordine

`statistiche()` elenca i nodi che nessuno nomina, tagliati a venti. Il Python
li dava in ordine di inserimento — cioe' l'ordine in cui i file erano stati
letti o i nodi salvati — e siccome la lista e' tagliata, quell'ordine
incidentale **decideva quali orfani si vedono**. Stessa forma di D94, in
piccolo. Adesso in ordine alfabetico da tutte e due le parti.

### Quello che il disco vero rifiuta

`Cartella::scrivi` rifiuta ogni percorso con un `..` dentro. Non e' paranoia
astratta: un percorso arriva da uno slug, uno slug arriva da un titolo, e un
titolo puo' arrivare da un testo che NOVA ha letto da qualche parte. Non c'e'
nessun caso legittimo in cui un nodo debba scrivere fuori dalla cartella
dell'utente.

E l'elenco non segue i collegamenti simbolici: seguirli vorrebbe dire leggere
come nodo un file che sta fuori dal vault, e poi **riscriverlo li'**.

### Cosa non e' portato, e si vede

Il registro accoda una riga; a comporla e' chi chiama, perche' cosa vada in un
registro non lo decide chi tiene i file. E `nova-nodi` adesso dipende da
`nova-guasti` — una direzione sola, perche' `nova-guasti` non deve sapere che
esiste un vault.

---

## 4 settembre 2026, tarda notte — CANT-2 comincia dalle parole, non dalle mani

Sessanta strumenti in quindici file: le mani di NOVA sul PC. Ma il primo pezzo
da portare non e' quello che **fanno** — e' quello che **sono**.

Uno strumento e' tre cose. La dichiarazione (nome, descrizione, parametri,
rischio), la guardia (posso farlo senza chiedere?), e il fare. La
dichiarazione e' quella che pesa di piu' e sembra la piu' innocua: sono 26.573
caratteri di schema JSON — circa 7.600 token, il 42% del contesto in certe
configurazioni — che il modello rilegge a ogni richiesta, e su cui **sceglie
quale strumento usare**.

Quindi una parola diversa in una descrizione e' un comportamento diverso, e
non c'e' nessun tipo che se ne accorga. Lo so per averlo gia' fatto: avevo
«rafforzato» il testo di `kb_note` e l'avevo peggiorato da 3 su 4 a 1 su 6.

### Estratte, non ricopiate

Sessanta descrizioni trascritte a mano sarebbero sessanta occasioni di
cambiare un carattere che il modello legge. Le ho **estratte dal registro
vivo** con uno script, che sta nel repository perche' il metodo vale quanto il
risultato.

Ma un estrattore che lavora con espressioni regolari sul codice sorgente di
sessanta lambda e' comodo e inaffidabile. Percio' si verifica da solo: rende
ogni modello di anteprima con piu' insiemi di argomenti e lo confronta con
l'anteprima vera. Cosi' ha scoperto da solo che quattro f-string su piu' righe
le stava prendendo a meta' — e il risultato era un'anteprima piu' corta,
plausibile, e sbagliata.

### E la verifica aveva lo stesso buco che cercava

`automazione_crea` e' passata lo stesso. La sua anteprima continua su una
seconda riga, il modello estratto si fermava alla prima, e la verifica non se
n'e' accorta perche' costruiva gli argomenti di prova **dai campi che il
modello nominava** — cioe' da cio' che stava provando. Un modello a cui manca
un campo non puo' essere smentito da un corpus ricavato dal modello stesso.

E' D104 in miniatura, dentro lo strumento scritto per evitare D104. Adesso i
campi si prendono dai parametri dichiarati dello strumento, e
`automazione_crea` viene scartata come deve.

Quarantasei modelli verificati, quattordici anteprime scritte a mano — quelle
con un «se» vero dentro. Il linguaggio dei modelli ha quattro forme e si
ferma li': uno che cresce a forza di casi speciali smette di essere una
semplificazione e diventa un secondo linguaggio da imparare.

### Il banco, e cosa ha trovato

Confronto carattere per carattere sullo schema. Ha trovato subito una
divergenza che nessuna prova sui tipi avrebbe visto: in Python `items` sta
**prima** di `description`, perche' e' l'ordine in cui e' scritta la
dichiarazione; io lo mettevo dopo. Stesso JSON per un parser, due prompt
diversi per un modello.

Verificato che il banco morda cambiando **una parola** in una descrizione
Rust: rosso al carattere 136.

### Una differenza dichiarata invece che scoperta

Se il modello manda un booleano dove serve una stringa, il Python inciampa
dentro l'anteprima e `describe_call` ripiega sulla riga generica; il Rust non
ha niente che possa fallire e la riga la scrive lo stesso. Su cinquanta casi
storti il Python ripiega tre volte.

Riprodurre l'inciampo vorrebbe dire simulare gli errori di tipo di Python, che
e' assurdo. L'ho scritto nel banco come differenza voluta, con il motivo:
nessuna delle due mente all'utente, e quella del Rust dice qualcosa in piu'.
Una differenza dichiarata e' una decisione; la stessa differenza trovata fra
sei mesi sarebbe un difetto.

---

## 4 settembre 2026, tarda sera — Le guardie, che erano sbagliate in tre modi insieme

Secondo pezzo di CANT-2: non cosa gli strumenti fanno, ma cosa gli e'
permesso. Tre domande — dove si puo' scrivere, quali comandi non si eseguono
mai, quando ci si ferma a chiedere.

La prima era sbagliata in tre modi tutti insieme, e tutti e tre erano **la
stessa lezione che avevo gia' scritto** (D56).

    p = str(Path(path).resolve()).lower()
    for prot in self.cfg.safety.protected_paths:
        pl = str(Path(prot)).lower()
        if p == pl or p.startswith(pl + "\\"):

1. Il percorso passa da `resolve()`, i protetti no: due spazi diversi. Sotto
   un punto di reinnesto — un pacchetto MSIX, una cartella reindirizzata su
   OneDrive — la protezione smette di funzionare **in silenzio**.
2. La barra rovescia e' scritta a mano: fuori da Windows quel confronto non
   scatta mai.
3. E per le cartelle autorizzate il confronto e' **senza separatore**.

Il terzo non l'ho dedotto, l'ho dimostrato con due cartelle e cinque righe:

    write_roots = [ .../dati ]
    dati/mio.txt          -> PERMESSO
    dati-altrui/tuo.txt   -> PERMESSO

Autorizzare una cartella ne autorizzava un'altra che le somigliava soltanto.
E' esattamente la frase con cui finisce D56 — «con il separatore in fondo, se
no `NOVA-vecchio` sta dentro `NOVA`» — scritta il 2 settembre, in un modulo
diverso, e mai arrivata qui.

La funzione giusta esisteva gia', in `dati.py`, col commento giusto. Adesso
sta in `nova/percorsi.py` e la usano tutti e due (D72).

### Il ripiego prudente che nascondeva un errore

Portando l'autonomia in Rust ho scritto `"ask_all"`. La costante vera e'
`"always_ask"`.

Il ripiego, che avevo messo apposta perche' «una configurazione illeggibile
non deve diventare fai pure», mandava quel nome su
`ChiediSeRischioso` — cioe' **chi aveva chiesto «conferma sempre» otteneva
«conferma solo se rischioso»**, senza un errore da nessuna parte.

Un ripiego indulgente maschera un valore sbagliato, e piu' e' ragionevole
meglio lo maschera. Adesso `capisci()` torna `None` per un nome che non
conosce, `dal_nome()` ripiega come prima, e c'e' una prova che pretende che i
tre nomi veri si capiscano **tutti e tre** — cosi' un nome sbagliato non puo'
piu' passare per una scelta prudente. La prova nel banco prende i nomi dalla
configurazione invece di riscriverli: riscriverli era proprio l'errore.

### Un divieto che sparisce e' peggio di un divieto che non c'e'

I comandi vietati sono espressioni regolari configurabili. Il Python fa
`except re.error: continue`: un motivo che non compila svanisce, e chi
l'aveva scritto crede di essere protetto.

In Rust il motore e' un altro e la sintassi non coincide del tutto — un
lookahead che Python accetta, `regex` lo rifiuta — quindi il problema qui e'
piu' probabile, non meno. `Guardie` tiene l'elenco dei motivi che non ha
capito e lo espone: chi costruisce le guardie puo' dirlo. Un buco dichiarato
si tappa; un buco silenzioso si scopre dopo.

### Una punteggiatura che e' un contratto

Il messaggio «scrittura non consentita fuori dalle cartelle autorizzate»
elenca le cartelle col `repr` di Python, che **raddoppia le barre**:
`'C:\\dati'` invece di `'C:\dati'`. E' un artefatto che trapela in un
messaggio che leggono il modello e, attraverso lui, l'utente.

L'ho riprodotto invece di pulirlo. Un messaggio d'errore e' un contratto
quanto un formato di file, e due meta' che dicono la stessa cosa con due
punteggiature diverse sono due voci. Se un giorno si pulisce, si pulisce da
tutte e due le parti insieme.

### E poi la stessa domanda al contrario

Chiuso il buco del separatore, ne restava uno all'opposto: se il confronto e'
**solo** sui nomi, un collegamento lo aggira.

Misurato, non immaginato. Una giunzione vera:

    mklink /J scorciatoia protetta

    \protetta\x.txt      -> bloccato
    \scorciatoia\x.txt   -> PERMESSO   (risolve in \protetta\x.txt)

Quindi le due domande **non sono la stessa**, e per un pelo:

- «se cancello questa cartella sparisce anche questo file?» si risponde sui
  nomi (D56), perche' chi cancella una cartella cancella i nomi che ci stanno
  sotto;
- «questa scrittura sta toccando un posto protetto?» no.

In una guardia si sbaglia verso il no, quindi vale l'**unione**: sta dentro se
lo dice il nome *o* se lo dice la destinazione. Per i percorsi protetti
l'unione protegge di piu'. Per le cartelle autorizzate rifiuta di meno — e
anche quello e' il verso giusto, perche' il caso vero e' l'opposto: sotto un
pacchetto MSIX `resolve()` porta i file fuori dalla loro stessa cartella, e
con la sola destinazione NOVA non potrebbe scrivere nemmeno in casa propria.

Dalla parte Rust la destinazione e' un **parametro obbligatorio** di
`puo_scrivere`, e non per comodita': un parametro che si puo' dimenticare e'
un parametro che si dimentica. Chi non ha modo di risolvere passa `None` e
resta la difesa sui nomi, che e' meno, ed e' meglio di una dimenticanza.

La prova Python fa una giunzione vera e la usa. Una prova che se la immagina
non prova niente — ed e' esattamente il difetto che si scopre quando qualcuno
ci ha gia' scritto dentro.

### Il formato, che sembra cosmesi

Ultimo pezzo della giornata: come si racconta un file al modello. L'ordine di
un elenco, la misura di un file, quante righe entrano in una lettura, come si
scrive una riga trovata da una ricerca.

Sembra cosmesi. Non lo e': quel testo e' cio' su cui il modello decide il
passo dopo, e una misura scritta in un altro modo o un troncamento a un
carattere diverso sono un contesto diverso.

Il punto piu' sottile e' l'arrotondamento. `f"{size:.0f}"` in Python
arrotonda **al pari**: 2560 byte sono «2 KB», non «3 KB». Non mi sono fidato
che il formattatore di Rust facesse la stessa cosa per la stessa strada — l'ho
scritto esplicito — e ho verificato che il banco lo veda, cambiandolo in
«mezzo sempre in su»:

    2560:       rust '3 KB' vs python '2 KB'
    2684354560: rust '3 GB' vs python '2 GB'

Settantotto misure, scelte attorno ai punti dove si cambia unita' e dove
l'arrotondamento decide. Un banco che le avesse provate a caso avrebbe potuto
non incontrarne nemmeno una: i valori che separano due implementazioni sono
pochi e stanno tutti sui bordi.

### Dove si ferma CANT-2

Le dichiarazioni, le guardie e il formato sono portati. Restano i **corpi**:
leggere davvero un file, elencare i processi, catturare lo schermo, chiamare
un indirizzo.

E' li' che CANT-2 smette di essere una traduzione. Un corpo non si confronta
col Python su un banco — si confronta col **sistema operativo**, e chiede a
`nova-platform` di crescere. E' lo stesso genere di punto di CANT-8: non una
difficolta' tecnica, una decisione. Meglio prenderla da svegli.

---

## 4 settembre 2026, tarda sera — I corpi: trentuno operazioni su una cartella vera

Preso il punto che avevo lasciato aperto: i **corpi** degli strumenti, quelli
che il disco lo toccano davvero. Tredici, la famiglia dei file.

Il banco qui non confronta funzioni. Costruisce **due cartelle identiche fino
ai byte**, esegue la stessa sequenza di trentuno operazioni — elenca, leggi,
scrivi, accoda, modifica, crea, copia, sposta, cancella, cerca, setaccia — una
col Python e una col Rust, e confronta due cose:

- quello che il modello leggerebbe, riga per riga;
- e alla fine, **le due cartelle**, file per file, byte per byte.

La seconda e' quella che conta davvero (D51): due implementazioni possono
raccontare la stessa cosa e lasciare due dischi diversi.

Una sola divergenza su trentuno, e la parola l'avevo inventata io: «Cartella
pronta» invece di «Cartella creata». Sembra niente. Non lo e': quella riga la
legge il modello, e «pronta» e «creata» non rispondono alla stessa domanda —
una dice che c'era gia', l'altra che l'ha fatta adesso.

### Tre cose che ho deciso invece di tradurre

**Le guardie sono il primo argomento di ogni corpo che scrive.** Non un
parametro opzionale, non un controllo dentro: un permesso che si puo'
dimenticare si dimentica, e in questo modulo non si puo' scrivere uno
strumento che scrive senza aver chiesto.

**Il fuso arriva da fuori.** La data di un file compare in ogni elenco, e una
funzione che si legge il fuso da sola cambierebbe risposta a marzo e a ottobre
senza che nessuna prova se ne accorga. E' la stessa scelta di `oggi` nel
vault. La conversione da istante a data l'ho messa in `nova-calendario`, dove
c'era gia' la direzione inversa: una seconda aritmetica del calendario, anche
corretta, e' una seconda da tenere allineata.

**Il Cestino e l'apertura stanno dietro un tratto**, e chi non li ha lo dice
invece di fallire in silenzio. Sono le uniche due cose di tutto il modulo che
cambiano da sistema a sistema — il resto e' `std::fs`.

### Il ramo che nessuno prova mai

`read_file` in Python ripiega su cp1252 quando un file non e' UTF-8. Sui PC
italiani quei file ci sono — un `.txt` salvato dal Blocco note dieci anni fa —
e senza quel ripiego NOVA direbbe «non e' un file di testo» di un file di
testo.

L'ho portato, tabella di conversione compresa, coi cinque byte che in cp1252
**non esistono**: un file che li contiene non e' cp1252, e leggerlo comunque
vorrebbe dire inventare dei caratteri.

Verificato che il banco lo veda, togliendolo:

    python '{B}/vecchio.txt (righe 1-1 di 1):\ncitta' perche''
    rust   "{B}/vecchio.txt non e' un file di testo (13 byte)."

Il corpus ha un file cp1252 dentro apposta. Senza, il ramo sarebbe stato
verde e vuoto — D104 di nuovo.

### E un difetto trovato leggendo

`delete_path` aveva **due copie** della strada per il Cestino: una in
`_nel_cestino`, con tanto di commento sul perche', e una scritta inline dentro
la funzione. Gia' divergenti: quella inline ripiegava solo su `ImportError`,
l'altra su qualunque errore. Due copie della stessa cosa nello stesso file,
scritte a venti righe di distanza.

### Una prova che avevo scritto a occhio

Nel provare la conversione delle date avevo scritto i valori attesi a mente:
`2026-09-05 22:10`. Erano sbagliati di un'ora e venti. Il vero era 23:30, e
me l'ha detto il Python quando gliel'ho chiesto.

Un valore atteso che si inventa non prova che il codice e' giusto: prova che
si credeva di sapere la risposta. Adesso nel commento c'e' scritto da dove
viene.

### La shell, e un limite che ho scritto invece di tapparlo

Il racconto di un comando: codice di uscita, cio' che ha detto, cio' di cui si
e' lamentato. Nove esiti confrontati, e uno vale per tutti — «(nessun
output)», perche' **un comando muto e un comando riuscito non sono la stessa
cosa** e chi legge deve poterli distinguere.

`run_python` non passa dalla guardia dei comandi. Non l'ho «sistemato»: i
motivi vietati sono espressioni regolari pensate per il testo di un comando di
shell, e applicarle a del codice Python darebbe falsi allarmi — «diskpart»
dentro una stringa — e mancherebbe comunque quelli veri, perche' quel codice
puo' lanciare qualunque cosa per vie che nessuna regola sul testo intercetta.
La difesa li' e' il rischio dichiarato: `run_python` e' Pericoloso, e sotto
autonomia normale si ferma a chiedere.

Un controllo che sembra proteggere e non protegge e' peggio di nessun
controllo, perche' chi lo vede smette di guardare. Sta scritto in cima al
modulo.

### I tasti, dove sbagliare non da' errore

`press_keys` traduce «ctrl+shift+esc» nella forma che capisce Windows. E' il
pezzo piu' pericoloso della famiglia, e non perche' sia difficile: una
traduzione sbagliata **non fallisce**, preme altri tasti — e li preme nella
finestra che ha il fuoco, cioe' quella dove l'utente sta lavorando.

Diciassette combinazioni confrontate, e quattro che devono **rifiutarsi**:
`ctrl`, `ctrl+alt`, la stringa vuota, un `+` da solo. Una combinazione fatta
di soli modificatori non e' una combinazione, e mandarla vorrebbe dire premere
qualcosa a caso addosso a chi sta scrivendo.

### Un fuso non e' un numero

Qui il banco ha trovato un difetto di progetto, non di traduzione.

Avevo fatto passare il fuso come **un** intero — una scelta che sembrava
coerente con tutte le altre («il mondo arriva da fuori»). Il banco ha
confrontato quattro istanti, e due sono usciti sbagliati di un'ora:

    0:          rust 'giovedi 01/01/1970 02:00:00'
                python 'giovedi 01/01/1970 01:00:00'

Perche' avevo calcolato il fuso **oggi**, che e' settembre, e l'avevo
applicato a gennaio. Un fuso cambia due volte l'anno: un file modificato a
gennaio ed elencato a luglio esce con un'ora sbagliata, e nessuno se ne
accorge finche' non guarda due volte lo stesso file in due stagioni.

Adesso il fuso e' un **tratto** — `secondi_in(istante)` — e non un numero.
Non e' pignoleria di tipi: un numero si puo' passare senza pensarci, un
tratto obbliga chi chiama a rispondere alla domanda «quando?». E' la stessa
forma della destinazione obbligatoria in `puo_scrivere` (D118).

### «Cosa dice questa pagina» lo chiedevano in due

`cerca._testo` per le pagine lette col browser, `tools/web._clean` per quelle
scaricate. Due funzioni per la stessa domanda, e — come tutti gli elenchi
separati — sapevano cose diverse:

- una toglieva `<svg>` e `<head>`, l'altra `<template>`;
- solo una schiacciava lo **spazio unificatore**, quindi l'altra lasciava nel
  contesto del modello un carattere che sembra uno spazio e non lo e';
- e si spartivano le righe vuote con due regole diverse.

Nessuna delle differenze era voluta: erano due funzioni scritte in due
momenti. Adesso c'e' `nova/html_a_testo.py`, che e' l'unione — ogni regola che
una delle due aveva serviva a qualcosa.

### Il corpus con dentro la trappola

Nel banco ho messo otto entita' — `&oelig;`, `&thorn;`, `&notin;`, `&brvbar;`
e altre — **sapendo** che la mia tabella scritta a mano non le conosceva.

Non e' un dispetto: e' l'unico modo di sapere dove finisce una tabella. Il
banco ha risposto:

    python 'oe y th d ... non in'
    rust   '&oelig; &yuml; &thorn; &eth; &curren; &brvbar; &not; &notin;'

Ventisette pagine su ventotto identiche, e la ventottesima era quella che
avevo messo per farla fallire. **Vedere dove finisce una tabella e' meglio che
scoprirlo** — scoprirlo vuol dire che un giorno il modello legge `&copy;` in
mezzo a una frase e non sa cosa farne.

Quindi ho smesso di scriverla a mano: duemilacentoventicinque entita',
estratte dal dizionario di Python come le dichiarazioni degli strumenti
(D112).

E anche l'estrazione ha avuto il suo inciampo. La prima versione ne prendeva
**106**, perche' scartavo i nomi che finiscono col punto e virgola — e nel
dizionario di Python quasi tutti stanno solo in quella forma. Centosei e' un
numero abbastanza plausibile da non far sospettare niente: se non avessi
saputo che le entita' HTML sono migliaia, l'avrei accettato.

### La regola che con duemila nomi comincia a contare

Con una tabella di sessanta voci, «il nome piu' lungo che combacia» era una
finezza. Con duemila e' necessaria: `&notin` non e' `&not` seguito da «in», e
`&sub` non e' l'inizio di `&subseteq`. Il lettore prende sempre il piu' lungo.

### E un numero che non tornava per un centesimo

Ultimo pezzo della giornata: come si racconta un ricordo al modello. Sembra il
piu' innocuo di tutti, ed e' quello dove un dettaglio taciuto cambia cosa il
modello **crede**: un nodo senza la confidenza e' un nodo trattato come una
certezza, e un corpo tagliato senza dirlo fa credere di aver letto tutto.

Sei ricordi confrontati, e uno non tornava:

    confidenza 0.955  ->  python 0.95, rust 0.96

Non e' un arrotondamento diverso: e' che `0.955` in binario e' **poco meno**
di 0.955 — `0.95499999999999996` — e Python formatta il valore vero, che sta
sotto la meta'. Io moltiplicavo per cento, e la moltiplicazione porta il
prodotto esattamente a `95.5`, cioe' proprio sulla meta'.

L'errore non era nell'arrotondamento. Era nella moltiplicazione, che il
formattatore non fa.

La cosa interessante e' che qui la scelta giusta e' **l'opposta** di quella
che avevo fatto poche ore prima per la misura di un file, dove il conto a mano
va benissimo: li' i numeri sono interi divisi per potenze di 1024, che in
binario sono esatti, e non c'e' nessun errore da introdurre. Le due scelte
sembrano incoerenti e non lo sono — dipende da che numeri passano di li'. Sta
scritto in tutti e due i posti, perche' chi legge uno solo dei due penserebbe
che l'altro e' sbagliato.

### Gli appunti che erano di Windows, e un guasto vecchio venuto a galla

Gio ha corretto la rotta, e la correzione e' architettonica: «più che pezzi di
windows devono essere pezzi di nova. Deve essere il più indipendente possibile
da windows, quasi windows gli si deve poggiare sopra». E' D130.

Non e' una questione di stile. Contati, i punti dove PowerShell non e' uno
strumento che NOVA usa ma cio' che la regge sono **quattordici**: gli appunti
*sono* `Get-Clipboard`, il volume *e'* `SendKeys`, la cattura dello schermo
*e'* `Add-Type System.Drawing`. Dove non c'e' PowerShell, quelle capacita' non
esistono affatto.

Il primo pezzo rifatto sono gli appunti, perche' sono i piu' piccoli e si
possono provare per davvero: `nova-platform` che chiama Win32 diretto —
`OpenClipboard`, `GetClipboardData`, `SetClipboardData` — e un binario
`nova-appunti` che NOVA preferisce, col ripiego PowerShell che resta ma
**dichiarato**. Costo: 179 ms contro 19, e di quei 19 quasi tutti sono l'avvio
del processo; la chiamata al sistema e' microsecondi.

Ma la cosa che conta di piu' e' venuta fuori di traverso. Mettendo le due
strade una accanto all'altra per verificare che scrivessero negli appunti
*veri* — quelli di sistema, non una copia nostra — la verifica falliva:

    scritto      : "perché città però — «virgolette» e un'emoji 😀"
    letto diretto: "perché città però — «virgolette» e un'emoji 😀"  uguale: True
    letto da _ps : "perch? citt? per? - ?virgolette? e un'emoji ??"  uguale: False

Il mio primo sospetto era la mia stessa riga di comando, e infatti la prima
misura era contaminata: gli accenti si rompevano prima ancora di arrivare agli
appunti. Ho rifatto la misura da un file, cosi' il trasporto non poteva
contaminare il risultato. Il guasto e' rimasto.

Non erano gli appunti. Era `_ps`: PowerShell scrive su stdout con la tabella
codici della console, e noi leggevamo UTF-8. Il guasto e' vecchio quanto la
funzione — chi non ha costruito il binario passa ancora di li' — e nessuno se
n'era accorto perche' non solleva niente: nessun errore, uscita zero, solo il
testo storpiato. Per un utente italiano, quasi ogni riga.

Si ripara con una riga, e la riga va messa **dentro `_ps`** perche' di li'
passano tutte e quattordici le capacita'. E la prova che lo tiene fermo non
guarda la strada nuova: guarda quella **vecchia**, perche' e' li' che il
guasto stava.

Resta il fatto che l'ho trovato per caso, e vale la pena dirlo: l'ho trovato
perche' D130 mi ha costretto a mettere due implementazioni una accanto
all'altra e a chiedere se dicessero la stessa cosa. Non stavo cercando questo.

### Il volume, e un ripiego che rispondeva a un'altra domanda

Secondo pezzo di D130, e il peggiore dei quattordici. Per mettere il volume a
meta', il ripiego manda cinquanta pressioni simulate del tasto «volume giu'»
per arrivare a zero, poi venticinque di «volume su» — mezzo volume per
pressione — con il timeout a novanta secondi. Poi risponde:

    Volume impostato a circa 50%.

«Circa» non e' modestia: e' che non ha letto niente. Non c'e' modo di leggere
il volume a colpi di tasto, e se una pressione si perde nessuno se ne accorge.

Ma il guasto serio e' il muto. Lo strumento dichiara `mute: true` = silenzia.
Il ripiego manda il tasto «muto» di Windows, che **inverte**. Chi chiede
«silenzia» con l'audio gia' silenzioso se lo ritrova acceso — cioe' ottiene
l'opposto di quello che ha chiesto, e la risposta gli dice che e' andata bene.
E' la stessa famiglia di `ask_all`/`always_ask`: un ripiego che sembra
prudente e risponde a un'altra domanda (D132).

Adesso il volume si chiede a Core Audio, che e' chi lo tiene: si legge, si
imposta, si rilegge. Il muto si **imposta** — chiederlo due volte lo lascia
muto — e il livello sopravvive al muto, come deve. Il binario si chiama
`nova-volume` e sono spariti anche `pycaw` e `comtypes`, due pacchetti Python
che stavano nei requisiti solo per questo. La prova che conta e' la piu'
stupida: chiedere due volte la stessa cosa e guardare se la seconda torna
indietro.

E ho chiuso il nodo che D130 aveva lasciato aperto: i tratti erano dichiarati
e non li implementava nessuno. `nova-core/src/caps_sistema.rs` e' l'unico
posto in cui e' scritto «su questa macchina, chi sa fare cosa» —
`nova-strumenti` continua a non conoscere `nova-platform`, e `nova-platform`
continua a non sapere per chi lavora.

### Una prova rossa a caso, e una lezione che non si era mossa

Facendo girare la suite Rust dopo il volume, una prova e' diventata rossa:
`cio_che_finisce_in_tempo_non_viene_toccato`, che verifica una cosa banale —
un lavoro che finisce subito non deve risultare interrotto.

Non era rotto niente. La generazione dell'interruzione e' globale, come deve
essere: c'e' un solo NOVA e un solo pulsante «ferma». Ma cargo fa girare le
prove in parallelo, e la prova accanto chiama `ferma()` di proposito: se
capita mentre questa sta fra il suo `gettone()` e il suo `select!`, si vede
interrompere un lavoro gia' finito.

La cosa che vale la pena scrivere non e' il rimedio — un lucchetto, quattro
righe. E' che l'osservazione era **gia' scritta**, dieci righe piu' sotto,
dentro `l_esito_passa_intatto`: «il contatore e' globale e i test girano in
parallelo, verificarlo qui produce un test che fallisce a caso». Chi l'aveva
capito per il contatore non l'aveva riportato sulle altre tre prove dello
stesso modulo (D72), e il guasto e' venuto fuori settimane dopo, sotto carico,
per caso.

Una prova rossa a caso viene ignorata. Una prova ignorata non e' una prova.

### Le notifiche, dove il costo non era dove me lo aspettavo

Terzo pezzo di D130, e mi ha corretto il metodo.

Ero partito convinto: la notifica passa da PowerShell, quindi il costo e' il
processo PowerShell, quindi la riscrivo in Rust e il costo sparisce. Ho
misurato prima di scrivere, ed era falso:

    una notifica: 9.300 ms

Novemila e trecento. Il processo PowerShell ne spiega trecento. Gli altri
novemila sono una riga: `Start-Sleep 9`. E non e' sciatteria di chi l'ha
scritta — il fumetto dell'area di notifica muore insieme a chi possiede
l'icona, quindi qualcuno **deve** restare li' per tutta la sua durata.
Riscrivere la chiamata in Rust avrebbe tolto il tre per cento e lasciato NOVA
ferma nove secondi lo stesso.

Il difetto non era la shell. Era **chi aspetta**: novemila millisecondi in cui
NOVA non fa nient'altro, spesi a guardare un fumetto che sta gia' guardando
l'utente.

Quindi non ho tolto l'attesa — non si puo' — ho cambiato chi la paga.
`nova-notifica` nasce, mostra, aspetta e muore da solo; NOVA lo lancia e se ne
va. Misurato dopo: **5 ms**. Il fumetto e' identico e dura uguale.

Due code oneste. La prima: `Ok` adesso vuol dire «consegnata», non «vista» —
non si aspetta l'esito, quindi non si puo' sapere se il fumetto e' comparso.
Per una notifica va bene, perche' l'unico giudice di «e' comparsa?» e' la
persona davanti allo schermo e non ha un'API; ma va scritto nel tratto, e c'e'
scritto. La seconda: mi aspettavo di trovare anche un guasto di virgolette —
il ripiego incolla il messaggio dentro una stringa di PowerShell — e ho
provato apostrofi, virgolette doppie, `$(Get-Date)`, backtick, a capo, pipe.
Passano tutti. Non ogni sospetto e' un difetto, e vale la pena scriverlo tanto
quanto i difetti veri.

La lezione la porto sugli undici pezzi che restano: prima di riscrivere una
capacita' si misura **cosa costa davvero**. Se il costo e' la shell si toglie
la shell; se e' un'attesa dovuta si sposta l'attesa; e se non si guarda, si
riscrive la cosa sbagliata con molta cura (D134).

### Erano sei. Erano dieci. Ed erano tre difetti diversi

Prima di scegliere il quarto pezzo di D130 volevo misurare gli undici che
restano — e' D134, appena scritto. Cercando le chiamate a PowerShell per
misurarle, ne sono uscite altre cinque che il mio `grep` non aveva visto.

Il guasto della codifica riparato stamattina in `_ps` era **in dieci posti**,
in cinque moduli, e non era nemmeno lo stesso guasto:

    system.py   diceva UTF-8, PowerShell scrive nella tabella della console
                -> «perch? citt? per?»
    apps.py     non diceva niente, quindi cp1252
                -> «perchÃ© cittÃ  perÃ²»
    files.py    idem
    seed.py     idem del primo, terza copia privata della stessa funzione
    shell.py    UTF-8 anche su cmd.exe, che scrive in OEM cp850
                -> «citt? per? ?.txt»

`apps.py` sono `list_windows` e `list_installed_apps`: i **titoli delle
finestre aperte** e i nomi delle applicazioni installate, cioe' proprio i due
posti dove gli accenti ci sono per forza. `seed.py` e' peggio: i nomi delle
cartelle dell'utente finiscono dentro il vault, dove restano. Un ricordo
storpiato non e' un errore che passa.

E `shell.py` e' il tool con cui l'**utente** fa girare i suoi comandi. Su un
file chiamato «città però ù.txt»:

    prima:  'citt? per? ?.txt'
    dopo:   'città però ù.txt'

La cosa che non mi aspettavo: le cure non sono la stessa. A PowerShell la
codifica si **chiede** — una riga prima del comando. A cmd.exe no: si potrebbe
mettere `chcp 65001` davanti al comando dell'utente, ma vorrebbe dire cambiare
l'ambiente in cui gira il *suo* programma, e i programmi vecchi ci si perdono.
Li' si legge nella tabella che cmd usa davvero — che e' quella OEM, cp850, e
**non** e' quella che usa Python, cp1252. Due tabelle diverse sulla stessa
macchina, e chiedere all'una i caratteri dell'altra non da' un errore: da'
lettere sbagliate. E al Python figlio si dice `PYTHONIOENCODING`, perche'
senza console ripiega sulla codifica locale.

Tre fatti diversi, non una preferenza fra tre.

Il posto solo e' `nova/powershell.py`, alla decima occorrenza invece che alla
seconda (D62). Ma la parte che conta della prova non e' quella che verifica la
funzione: e' quella che **conta i posti** da cui NOVA avvia una shell. Le
prove che verificano una funzione passavano anche prima, ognuna nel suo
modulo, mentre nove chiamate su dieci erano rotte. Cio' che tiene ferma una
riparazione non e' una funzione giusta: e' che non ce ne siano altre.

Una nota su me stesso. La prima versione di quella prova e' morta con
«carattere di terminazione mancante nella stringa»: avevo scritto
`Write-Output 'perché ... un'emoji'` e l'apostrofo di «un'emoji» ha chiuso la
stringa di PowerShell. La prova scritta apposta per parlare del guaio delle
virgolette ci e' cascata dentro alla prima riga. L'ho lasciato scritto nel
commento, perche' e' l'argomento migliore che ho per D130: se ci casca chi sta
guardando proprio quello, comporre comandi incollandoci dentro dei dati non e'
una tecnica da migliorare — e' una strada da non prendere.

### «Quattordici», e un esempio che non avevo mai guardato

Prima di scegliere il quarto pezzo volevo fare quello che avevo appena scritto
in D134: misurare cosa costa davvero ognuno di quelli che restano. Ho misurato:

    system_info          1.543 ms
    list_processes         645 ms
    list_installed_apps    594 ms
    list_windows           275 ms
    get_datetime             0 ms

`system_info` costa quasi un secondo e mezzo, piu' di tutte le altre messe
insieme, ed e' anche quella che il modello chiede piu' spesso all'inizio di
una conversazione. L'ordine se l'e' scelto da solo.

Ma poi ho contato, e la parte utile e' qui.

«Quattordici punti in cui PowerShell regge NOVA» me l'ero **ricordato**, non
misurato, e nel frattempo l'avevo scritto in D130, nel diario, in due commenti
di codice Rust e in tre messaggi di commit. Contate con un analizzatore di
sintassi: ventiquattro funzioni, di cui tredici strumenti esposti al modello.

Il numero sbagliato non fa danno. L'esempio si'. Fra i tre che avevo dato —
«gli appunti *sono* Get-Clipboard, il volume *e'* SendKeys, la cattura dello
schermo *e'* Add-Type System.Drawing» — il terzo e' **falso**. La cattura dello
schermo non passa da PowerShell affatto: usa `mss` e `PIL`. Quel
`System.Drawing` che ricordavo e' delle notifiche, cioe' proprio il pezzo che
avevo appena finito di riscrivere.

Se avessi seguito il mio stesso documento, sarei andato a riscrivere una cosa
che quel problema non ce l'ha. (Ne ha un altro — due pacchetti Python — che e'
una decisione diversa e va presa a parte.)

La cosa che voglio ricordare: **un numero preso a memoria porta con se' la
stessa sicurezza di uno contato, e nessuno dei due segnala su di se' quale dei
due e'.** «Quattordici» suonava misurato. Non lo era (D136).

E siccome un elenco scritto a mano invecchia — in avanti quando si porta un
pezzo e ci si dimentica di toglierlo, all'indietro quando se ne aggiunge uno e
non si scrive — la tabella in `verso_la_beta.md` adesso ha una prova che la
lega al codice nei due versi. Alla prima esecuzione ha trovato subito un
errore mio: ci avevo messo `list_processes`, che usa `psutil` e non una shell.
Scritta cinque minuti prima, sbagliata dieci minuti dopo, corretta da una
prova. E' esattamente il motivo per cui la prova esiste (D46).

### Il pezzo piu' caro, e due difetti che col tempo non c'entravano

`system_info` costava **1.543 ms**: piu' di tutte le altre capacita' messe
insieme, ed e' quella che il modello chiede per prima quando vuole sapere dove
si trova. Chiesta alle API invece che a una query WMI dentro una stringa: 41
ms. Trentotto volte meno.

Ma il tempo e' la parte noiosa. Confrontando le due risposte una accanto
all'altra sono venuti fuori due difetti che con la velocita' non c'entrano
niente.

**Il primo.** La descrizione dello strumento diceva «CPU, RAM, disco,
batteria, rete». La batteria non la dava, la rete nemmeno. E quella riga non
e' documentazione: e' testo che il modello legge e su cui decide. Un modello
che vuole sapere se il portatile e' attaccato alla corrente chiamava questo,
non trovava niente, e non aveva modo di distinguere «la batteria non c'e'» da
«lo strumento non me l'ha detta». Adesso la batteria c'e' — e su un fisso c'e'
scritto «nessuna (e' un fisso)», perche' il silenzio direbbe «non lo so». La
rete continua a non esserci, e la descrizione ha smesso di prometterla.

**Il secondo.** I numeri:

    RAM_GB        : 31,1
    Dischi        : C: 72.5GB liberi, D: 1248.7GB liberi

Virgola nella prima riga, punto nella terza. Due formattatori diversi di
PowerShell dentro la stessa risposta, tutti e due nella lingua dell'utente. Chi
legge e' un modello che ci deve fare un conto, e «31,1» lo puo' leggere come
311. Adesso passa JSON con interi di byte, e a scriverli per una persona pensa
`dati.pesa`, che esisteva gia' (D99) e di regole ne ha una sola.

### E la strada nuova diceva una cosa che la vecchia diceva giusta

Questa e' la piu' utile della giornata.

Il primo `nova-sistema` funzionante rispondeva:

    "sistema": "Windows 10 Pro 25H2"

Su una macchina con Windows 11. Leggevo `ProductName` dal registro — la fonte
diretta, quella che sostituisce la query. E il registro **dice Windows 10**:
Microsoft ha lasciato fermo quel valore apposta, perche' i programmi che lo
leggevano per decidere non si rompessero. La query WMI che stavo buttando via
diceva «Windows 11 Pro», e diceva giusto.

Se avessi misurato solo il tempo — 41 ms contro 1.543 — avrei archiviato la
sostituzione come un miglioramento puro e messo in mano al modello un dato
sbagliato su ogni PC con Windows 11. Me ne sono accorto solo perche' avevo la
risposta vecchia sotto gli occhi mentre guardavo quella nuova.

**Una fonte piu' diretta non e' per forza una fonte piu' vera** (D138). Il dato
che non mente e' il numero di build: 22000 e' la prima di Windows 11, e la
correzione sta in una funzione pura con le sue prove, perche' il giorno che
qualcuno la trova strana e la toglie, le prove glielo dicano.

### L'elenco delle applicazioni, e un taglio che nessuno dichiarava

594 ms contro 55, e questa volta il porting e' filato: stesse tre chiavi di
registro, lette direttamente invece che con `Get-ItemProperty`. Le 229
applicazioni tornano identiche.

«Identiche» pero' ha voluto dire due domande, non una. La prima verifica che
avevo scritto diceva «gli elementi sono gli stessi» e passava. Ma un elenco
non e' un insieme: chi lo legge lo legge **dall'alto**, e il modello sulle
prime righe ci decide. `Sort-Object` di PowerShell ordina secondo la lingua
del sistema; un ordinamento per punto di codice avrebbe messo «Zoom» prima di
«Ärger» su una macchina tedesca — stessi elementi, elenco diverso, e la mia
prova sarebbe rimasta verde. Adesso il confronto e' in posizione, riga per
riga (D139).

E l'ordinamento in Rust ha un secondo criterio che sembra pignoleria e non lo
e': a parita' di lettere, il nome com'e' scritto. Senza, quale fra «Steam» e
«STEAM» sopravvive alla deduplicazione lo deciderebbe l'ordine in cui il
registro risponde — cioe' niente — e due esecuzioni della stessa domanda
potrebbero dare due risposte.

**Il difetto vero pero' non c'entrava col porting.** L'elenco finiva con
`names[:250]`. Un taglio, in silenzio. Su questa macchina le applicazioni sono
229 e non scatta mai; su una con trecento, il modello ne riceve 250, cerca un
nome che sta nelle ultime cinquanta, non lo trova e conclude che non e'
installato. Adesso il taglio si dichiara: quante ne mancano, quante sono in
tutto, e come vederle (D129).

Una nota sulla prova di quel taglio. La prima versione diceva: «se ce ne sono
piu' del massimo, controlla che lo dica». Su questa macchina non ce ne sono
piu' del massimo, quindi non controllava niente e passava — verde **per
assenza**, che e' il modo peggiore di essere verdi. Adesso abbassa il massimo
a cinque e guarda cosa succede davvero.

### Le finestre: la funzione c'era gia', ma nel posto sbagliato

Prima di scrivere `EnumWindows` sono andato a guardare se c'era gia' — e
c'era. `elenca_finestre()` viveva dentro `windows_uia.rs`, il backend di UI
Automation, e faceva esattamente questo: `EnumWindows`, `GetWindowTextW`, il
nome del processo, il pid.

Ma non usava UI Automation. Nemmeno una riga. Stava li' per come e' cresciuto
il file, e la conseguenza era che chi voleva solo sapere che finestre sono
aperte doveva far partire un thread COM e un'intera automazione per una
domanda che non ne ha bisogno. L'ho spostata in `finestre.rs`, dove vivono
gia' le altre cose che governano la scena senza passare da UIA. Spostata, non
riscritta (D99).

**E la strada vecchia rispondeva a un'altra domanda.** Questa e' la parte che
conta:

    Get-Process | Where MainWindowTitle   ->  quali processi hanno una
                                              finestra principale
    EnumWindows                           ->  quali finestre esistono

Sono due domande diverse, e lo strumento dichiarava la seconda. Un browser con
tre finestre ne mostrava una. NOVA non vedeva la **propria** seconda finestra:
`io.nova.assistente-siw` c'e', e nel vecchio elenco non compariva.

Quindi qui, al contrario del pezzo precedente, le due risposte **non devono**
combaciare — e una prova che pretendesse che combacino sarebbe una prova che
difende il difetto. Nove finestre contro undici, e le due in piu' sono vere.

Nel mezzo si e' recuperata anche una cosa buttata via: `EnumWindows`
restituisce le finestre in ordine di **pila**, dalla piu' in primo piano alla
piu' in fondo. `Get-Process` le ordinava per nome del processo, e chi chiede
«cosa ho aperto» quasi sempre intende quella davanti (D140).

Una sola esclusione, e scritta: `Progman` e `WorkerW`, cioe' lo sfondo del
desktop. Sono finestre visibili con un titolo — «Program Manager» — e
passerebbero ogni filtro, ma nessuno che chieda «che finestre ho aperte»
intende quelle. Un'esclusione taciuta e' un elenco che mente.

E una nota sulla prova: la verifica «vede piu' di una finestra per programma»
puo' non avere niente da guardare, se in quel momento nessun programma ne ha
due. In quel caso non passa e non fallisce: **lo dice**. Una prova che diventa
verde perche' non ha trovato niente da provare e' peggio di una che manca.

### Il pezzo dove non contava la velocita'

Stavo per portare `focus_window`, `close_application` e `open_application`
perche' erano i prossimi nella lista. Prima di scrivere, ho misurato cosa
selezionava `close_application` — e mi sono fermato li' per il resto del
pomeriggio.

Il nome che l'utente passa finisce dentro un `-like` di PowerShell, cioe'
dentro un linguaggio di modelli:

    name='*'       ->  292 processi
    name='?'       ->  292 processi
    name='[a-z]'   ->  292 processi

Duecentonovantadue su duecentonovantadue. Con `force` acceso e' `Stop-Process
-Force` su tutto il sistema, servizi compresi, da un argomento di **un
carattere**.

Lo strumento e' marcato pericoloso, quindi una persona approva. Ma l'anteprima
che quella persona legge diceva:

    Termina FORZATAMENTE '*'

In quella riga non c'e' niente che dica «292 processi». L'approvazione c'era e
non serviva a niente, perche' chi approvava non poteva sapere cosa stava
approvando.

E il caso concreto non era ipotetico. Sulla macchina di prova, in quel
momento, erano aperte due finestre del Blocco note:

    Senza titolo - Blocco note
    *napoli difesa - Blocco note

L'asterisco davanti al titolo e' quello che i programmi mettono quando c'e'
del lavoro non salvato. `close_application("notepad", force=true)` le prendeva
tutte e due, senza dialogo, senza «vuoi salvare». E l'anteprima diceva
soltanto «Termina FORZATAMENTE 'notepad'».

**Il rimedio non e' un modello piu' prudente.** Un modello piu' prudente e'
ancora un modello, e la prossima volta il carattere strano sara' un altro. Si
toglie: la ricerca e' per sottostringa, e `*` si cerca alla lettera.

E si separa la selezione dall'azione. Si elenca, si guarda cosa combacia, e si
chiude **un pid alla volta**. Un numero non ha caratteri jolly. Il binario non
ha nemmeno un modo di chiudere per nome: se non hai un pid, non hai scelto.

Poi l'anteprima. Adesso legge:

    Termina FORZATAMENTE 2 processi: Notepad.exe (pid 15432): «Senza titolo -
    Blocco note», «*napoli difesa - Blocco note»; Notepad.exe (pid 6300)
      ATTENZIONE: un titolo comincia per «*», che in molti programmi vuol dire
      lavoro NON SALVATO.

Il potere e' esattamente lo stesso di prima: se chiedi di chiudere, si chiude.
Cambia che tu lo veda (D141).

Una cosa che ho imparato di traverso. Avevo scritto, in tre posti, che con la
ricerca per sottostringa `*` «non trova niente». Falso: sulla macchina vera ha
trovato **un** processo, perche' quel titolo l'asterisco ce l'ha per davvero.
Uno invece di 292 e' la risposta giusta; zero sarebbe stata un'altra bugia,
piu' piccola. Corretto in tutti e tre.

### E una chiamata che puo' dire di no

Nello stesso pezzo, `focus_window`. Windows non lascia che un programma
qualunque rubi il primo piano: `SetForegroundWindow` riesce solo a certe
condizioni, e quando non riesce **non solleva niente** — fa lampeggiare
l'icona nella barra delle applicazioni e torna `false`.

Nessuno guardava quel valore. La risposta era «Finestra in primo piano: ...»
anche quando la finestra era rimasta esattamente dov'era, e il modello ci
costruiva sopra il passo successivo — clicca qui, scrivi la' — su una finestra
che non aveva il fuoco.

Adesso si chiede a `GetForegroundWindow` chi c'e' davvero davanti dopo il
tentativo, e le risposte sono tre invece di due: fatto; «Windows non l'ha
permesso, l'icona sta lampeggiando, un clic la porta avanti»; e l'errore vero.
Anche il binario le distingue nel codice di uscita — 0, 3, 1 — perche' un
rifiuto e un guasto non sono la stessa cosa e chi chiama deve poterlo dire
all'utente (D142).

### La tastiera, e una riga finita nella finestra sbagliata

Gli ultimi due strumenti marcati «ultima spiaggia». Volevo misurare cosa
arriva davvero scrivendo con le due strade di oggi — la libreria `keyboard` e
il ripiego `SendKeys` — quindi ho costruito una finestrella mia, apposta per
non toccare quelle dell'utente, e le ho scritto dentro.

Non le ho scritto dentro. Il risultato e' tornato vuoto in tutti e quattro i
casi, il che vuol dire che quel testo e' finito in **qualunque finestra avesse
il fuoco in quel momento**. Avevo dato per scontato che il fuoco fosse dove me
l'ero messo, e non l'avevo verificato. Poco dopo, chiedendo chi c'era davanti,
la risposta era: un gioco a schermo intero.

E' esattamente l'incidente contro cui la descrizione di quello strumento mette
in guardia, e l'ho fatto io mentre lo stavo studiando.

**Il difetto pero' non era il mio script.** Era che in tutta quella strada
nessuno guarda dove sta andando il testo. `SendInput`, `SendKeys` e `keyboard`
non hanno un bersaglio: mandano al sistema, che consegna a chi ha il fuoco in
quel millisecondo. E `type_text` rispondeva:

    Digitati 42 caratteri nella finestra attiva.

Vero, e inutile. Non dice quale, quindi nessuno — ne' il modello che ci
costruisce sopra il passo successivo, ne' la persona che legge — puo'
accorgersi che il testo e' andato altrove.

Adesso: il fuoco si legge **prima**, il suo handle si passa al binario, e il
binario **ricontrolla** e rifiuta se nel frattempo e' cambiato. Non e' un
doppione: fra il momento in cui una persona approva e il momento in cui i
tasti partono passa del tempo, e in quel tempo il fuoco si sposta. E
l'anteprima che quella persona legge adesso e':

    Digita nella finestra che ha il fuoco: ciao mondo
      La finestra e': «League of Legends (TM) Client» (League of Legends.exe)

La stessa forma di D141: il potere resta tutto, cambia che si veda dove va a
finire (D143).

Un guadagno di traverso: `SendKeys` e' un piccolo linguaggio — `{`, `}`, `+`,
`^`, `%`, `~`, `(`, `)` hanno un significato — e il Python li proteggeva con
un elenco di sostituzioni scritto a mano. `KEYEVENTF_UNICODE` non interpreta
niente, quindi non c'e' niente da proteggere, e passano accenti, virgolette
basse ed emoji che `SendKeys` non sa mandare.

E le combinazioni: i simboli come `ctrl+;` adesso si **rifiutano**, perche' il
tasto che fa «;» cambia con la disposizione della tastiera e premerlo alla
cieca su una tastiera italiana scriverebbe un altro carattere, in silenzio.
Rifiutare costa niente; premere il tasto sbagliato costa quanto vale la
finestra che lo riceve.

Ultima nota, sulla prova. La parte che scrive davvero non e' verificabile
mentre un gioco a schermo intero tiene il fuoco: `SetForegroundWindow` non
riesce a strapparglielo, ed e' giusto cosi'. La prova **non scrive alla
cieca**: dice che quella parte non e' provabile adesso ed esce con 2. Verde
per assenza sarebbe stato peggio di rosso (D53).

**Una cosa che resta aperta, e la scrivo invece di lasciarla nel non detto.**
In una delle prove il binario ha riferito di aver scritto — con il fuoco
verificato a ogni blocco di trentadue caratteri — e alla finestra non e'
arrivato niente. Puo' essere il gioco a schermo intero che si riprende il
primo piano fra un controllo e l'invio, oppure un difetto nel modo in cui
mando gli eventi. Non lo so, e non ho potuto guardarlo perche' su questa
macchina il fuoco e' occupato.

Quindi: la parte che verifica il fuoco e rifiuta di scrivere e' provata e
funziona; la parte che consegna i tasti **non e' verificata**, e la prova esce
2 invece di dichiararsi verde. Un verde che non so spiegare varrebbe meno di
un «non lo so» scritto (D53).

**Chiusa poco dopo.** Gio ha ridotto a icona il gioco, e con lo schermo libero
il testo arriva identico — graffe, accenti ed emoji comprese. Non era un
difetto dell'invio: era il gioco che si riprendeva il primo piano fra un
controllo e l'altro. Per un'ora ho avuto sotto gli occhi un sintomo che
sembrava un guasto del codice ed era una condizione della macchina. L'unica
cosa che mi ha impedito di andare a «riparare» codice sano e' stata la prova
che si rifiutava di diventare verde per assenza: se avesse detto «ok, non ho
potuto provarlo», avrei creduto che il problema fosse altrove e l'avrei
cercato li'.

### La semina del vault, e tre copie che funzionavano

L'ultimo pezzo con dentro PowerShell che non fosse uno strumento: la semina
del vault, cioe' cio' che scrive i primi ricordi di NOVA su chi sei e su
com'e' fatto il tuo PC. E' il posto dove un guasto non passa — un ricordo
sbagliato resta li', e il modello ci crede.

Dieci chiamate, e quasi nessuna aveva bisogno di una shell.

**Quattro erano `git`.** `git config --global user.name`, `git -C "{cartella}"
log ...`. Git e' un programma: si chiama. Passare da PowerShell aggiungeva
soltanto una stringa da comporre — e quella stringa si rompe su una cartella
con l'apostrofo nel nome. Quando si rompeva, la semina perdeva quel progetto e
non lo diceva a nessuno.

**Tre erano cose che NOVA sapeva gia'.** CPU e RAM chieste a WMI mentre
`nova-sistema` le legge dalle API. E le applicazioni installate con **la
stessa identica query di registro** di `list_installed_apps` — due copie della
stessa domanda, scritte in due momenti, che nessuno confronta mai.

Nessuna delle due dava fastidio: funzionavano. E' esattamente il motivo per
cui erano ancora li'. Una copia che funziona non si fa notare finche' non
diverge, e quando diverge lo fa in silenzio (D144).

Nella stessa passata ne e' saltata fuori una terza, che non c'entrava niente
con la semina: `runtime.py` aveva ancora la **quarta** copia di «dove sta
questo binario». `nova/binari.py` era nato mesi fa proprio perche' la terza
non diventasse la prima di dieci, e quel file non l'aveva mai usato.

Adesso `nova/macchina.py` e' l'unico posto da cui si chiede a questo PC com'e'
fatto.

E una cosa piccola che mi ha fatto sorridere. Fra le applicazioni installate,
il registro di questa macchina contiene davvero una voce chiamata:

    ${{arpDisplayName}}

Un modello di stringa che un installatore ha scritto nel registro senza
sostituirci dentro il nome vero. Non e' un'applicazione, e finiva nei ricordi
come se lo fosse.

### «Non si sovrappone a cio' che fa l'utente, lavora separatamente»

Gio mi ha fermato mentre perfezionavo la cosa sbagliata, e la correzione vale
piu' del pezzo che stavo scrivendo.

Stavo rendendo onesto `type_text`: verifica il fuoco, ricontrollalo ogni
trentadue caratteri, di' in che finestra hai scritto. Tutto giusto, e tutto
inutile rispetto alla domanda vera — perche' `SendInput` **prende la
tastiera**. Manda al sistema, il sistema consegna a chi ha il fuoco, e
chiunque sia li' in quel momento se lo ritrova addosso. Si puo' rendere
onesta; non si puo' rendere separata, perche' prendere la tastiera e' il suo
modo di funzionare.

La strada separata c'era gia', ed e' `ui.set_text`: parla all'**applicazione**
invece che alla tastiera. Non ha bisogno del fuoco, e mentre NOVA scrive li'
l'utente puo' continuare a scrivere altrove.

Quindi ho smesso di lavorare su quella sbagliata e sono andato a provare
quella giusta — che, ho scoperto, nessuna prova guardava. E aveva un difetto,
proprio contro la regola:

    scritto in un campo della Mappa caratteri, con il fuoco su un'altra
    finestra
    -> alla fine, davanti c'era la Mappa caratteri

**Non aver bisogno del fuoco non vuol dire non prenderlo.** Non lo prende
NOVA: lo prende il fornitore di accessibilita' di Windows, che per i controlli
classici implementa la scrittura con un `SetFocus` seguito da un messaggio. Ma
da dove sta la persona che stava scrivendo altrove, la differenza fra «l'ha
fatto NOVA» e «l'ha fatto Windows per conto di NOVA» non esiste.

Adesso `ui.set_text` e `ui.click` guardano chi c'e' davanti prima, fanno la
cosa, e rimettono a posto il primo piano se se lo sono preso. Se Windows non
lo permette non insistono: una lotta per il primo piano e' peggio di un primo
piano spostato (D145).

E la descrizione dello strumento diceva «non dipende da quale finestra ha il
fuoco» — vero per l'ingresso, falso per l'effetto. Adesso dice anche che il
primo piano resta dov'era, che e' la parte che all'utente interessa.

Due note su di me, in questa mezz'ora.

La prima: la mia prima chiamata a `ui.find` passava il filtro annidato
(`query: {role: ...}`) invece che piatto, e il demone ha risposto con tutto
l'albero. Per un minuto ho creduto di aver trovato un filtro che non filtra.
Era una chiamata scritta male da me — e visti dal chiamante, un filtro rotto e
un filtro mai arrivato si somigliano moltissimo.

La seconda: il `\r` in coda al testo riletto sembrava nostro. L'ho verificato
leggendo il campo **prima** di scriverci: c'era gia'. E' della Mappa
caratteri. Toglierlo nella prova e' giusto, toglierlo dentro NOVA sarebbe
correggere il campo di qualcun altro.

### Un posto dove rileggere i propri errori

Gio, oggi: *«ricordati sempre di scriverti dove sbagli, cosi' quando vuoi te
lo rileggi»*.

Gli errori miei erano gia' scritti — sono sparsi in questo diario, dentro le
voci dei pezzi in cui li ho fatti. Ma sparsi non si rileggono: si rilegge una
giornata, non una forma. Quindi adesso stanno anche raccolti in
[dove_ho_sbagliato.md](dove_ho_sbagliato.md), uno per voce, con tre cose
ciascuno: cosa credevo, cosa era vero, e **come me ne sono accorto** — che e'
l'unica delle tre che si puo' riusare.

Messi in fila, gli otto di oggi sono quattro forme sole:

1. ho **ricordato** invece di misurare (il numero quattordici, `0x70`, la data
   di un banco);
2. ho dato per scontata una **premessa** (che il fuoco fosse dove me l'ero
   messo; che gli argomenti fossero nella forma che credevo);
3. ho scritto una prova che **non poteva fallire**;
4. ho letto un **sintomo** come una causa.

La terza e' la peggiore, e vale la pena averla scritta: le altre tre le trova
qualcun altro — una prova, il compilatore, un errore. Una prova che non prova
niente non la trova nessuno. Passa.

E il promemoria, l'ultimo pezzo con dentro PowerShell: la versione di prima
**non funzionava affatto**. Tre livelli di virgolette annidate — un comando
PowerShell dentro una stringa, dentro `/TR` di `schtasks`, dentro un `cmd /c` —
e `schtasks` rispondeva «Opzione o argomento non valido: '-NoProfile'» anche
per «chiamare il dentista». Otto messaggi su otto. Nessuna prova lo guardava,
quindi nessuno lo sapeva: uno strumento dichiarato, promesso al modello nella
sua descrizione, e mai funzionante (D146).

Adesso l'attivita' e' un XML — programma e argomenti sono due campi distinti,
niente da annidare — e il messaggio dell'utente non entra nella riga di
comando affatto: sta in un file, e negli argomenti c'e' solo un percorso
scritto da NOVA. Provato per davvero: creato un promemoria per settanta
secondi dopo, aspettato, e Windows l'ha eseguito.

### Il Cestino, che e' la rete di sicurezza e si rompeva su un apostrofo

L'ultima cosa di CANT-2 che passava da una shell, e la piu' delicata di tutte,
perche' non e' una comodita': e' la premessa N2 del progetto — prima la
reversibilita', poi il permesso. Un file nel Cestino si recupera con due clic;
uno cancellato davvero no, e nessuna quantita' di conferme rimette a posto un
file che non c'e' piu'.

Passava da un comando PowerShell con il percorso incollato fra apici. Misurato
su quattro nomi:

    normale.txt                buttato
    L'anno scorso.txt          RIMASTO
    citta' pero'.txt           buttato
    con 'apici' dentro.txt     RIMASTO

Due su quattro. «L'anno scorso» e' un nome di cartella normale.

La cosa che mi ha fatto pensare: **il codice si comportava bene**. Tornava
«non ci sono riuscito», e chi lo chiamava si fermava invece di distruggere —
esattamente come deve. Ma il risultato, per chi lo usava, era che certi file
non si potevano cancellare, e il motivo era una virgoletta. La rete di
sicurezza c'era ed era la parte piu' fragile del sistema (D147).

Adesso passa da `IFileOperation`, quello che usa Esplora risorse quando premi
Canc: prende il percorso come oggetto. Cinque nomi su cinque, apostrofi,
accenti, emoji, punti e virgola e «e commerciali» compresi. Il ripiego
PowerShell resta e adesso raddoppia l'apostrofo — una riga, e funziona anche
lui — ma resta ripiego, perche' la riga giusta e' quella che non compone
niente.

Una nota sulla prova, che vale piu' del pezzo. La prima versione verificava
che il file non ci fosse piu'. **Sarebbe passata identica se il codice avesse
chiamato `unlink`** — cioe' se avesse distrutto invece di cestinare, che e'
l'unico difetto che qui conta davvero. Adesso va a cercare il file **dentro il
Cestino di Windows**, con `Shell.Application`. Cancellato e cestinato si
somigliano solo da fuori.

### Cosa NOVA si ricorda: la meta' dove sbagliare non lascia traccia

Chiuso il Cestino, CANT-2 non aveva piu' niente che passasse da una shell. Ma
CANT-2 non e' «togliere PowerShell»: e' portare gli strumenti, e il **fare**
della maggior parte di loro e' ancora Python. Il pezzo che vale di piu' e' la
memoria, perche' e' quella da cui dipende CANT-3.

`nova-memoria` sapeva gia' **pesare**: BM25, la fusione dei ranking, lo
spareggio sulla freschezza. Mancava la parte che con quei pesi **decide**: chi
entra nel contesto del modello e chi resta fuori.

E' asimmetrica, ed e' per questo che l'ho voluta fare con attenzione. Un nodo
pesato male sta nel posto sbagliato dell'elenco: si vede. Un nodo **scartato**
no — il modello risponde come se non esistesse, e nessuno, ne' lui ne'
l'utente, ha modo di accorgersene. Il difetto piu' grave della memoria e'
invisibile per costruzione.

I sei passi sono quelli del Python, nello stesso ordine e con le stesse
costanti. Le tre regole che portano una cicatrice ciascuna, e che ho tenuto
identiche:

- **chi e' nominato per nome salta il filtro sulla confidenza.** Chiedere
  «parlami di X» e ricevere zero risultati perche' X e' poco confidente non e'
  un filtro: e' una bugia;
- **il grafo prende a turno da ogni sorgente.** Prima il primo risultato si
  mangiava tutta la quota e il secondo e il terzo non contribuivano mai;
- **un vicino non puo' valere quanto una richiesta esplicita.** Senza il
  tetto, il vicino di un nodo nominato per nome valeva 350 e spingeva fuori
  dal contesto tutto quello che la ricerca aveva trovato.

Il banco pero' e' la parte di cui sono piu' contento. Non confronta i
punteggi — quelli erano gia' confrontati. Confronta **l'elenco scelto, il suo
ordine e la via con cui ogni nodo e' entrato**, contro il `KBEngine` vero e
non contro una sua copia: si costruisce un vault temporaneo, gli si chiede
`cerca`, e al Rust si passano gli stessi punteggi che il Python ha usato per
decidere. Cosi' se le due meta' divergono, divergono sulla **scelta**.

Perche' anche la via conta: un nodo entrato «da grafo» invece che «esatto»
vuol dire che la ricerca ci e' arrivata per un'altra strada. Il risultato
somiglia, e la strada e' un'altra — e la prossima volta, con altri dati, non
somigliera' piu' (D148).

Cinque scenari, e in tutti e cinque stessi nodi, stesso ordine, stesso
perche'.

### Il fratello del promemoria

Riparato `create_reminder`, sono andato a cercare chi altro creasse attivita'
pianificate. Uno: `pianifica`, cioe' il modo in cui NOVA si da' appuntamento
con se stessa. Stessa idea, stesso periodo, stessi difetti — perche' quando si
ripara una cosa in un posto la lezione non si sposta da sola (D72).

Ne aveva tre, e uno era vivo:

    «controlla l'agenda»  ->  registrata come  «controlla l"agenda»

Un apostrofo diventato virgoletta. NOVA si sarebbe posta una domanda diversa
da quella chiesta, all'ora giusta, senza che niente lo segnalasse. Gli altri
due: le virgolette doppie nell'istruzione erano **vietate** — una limitazione
scritta nel codice e dichiarata all'utente pur di non affrontare l'escaping,
quindi «cerca "casa in affitto"» non si poteva programmare — e la data usava
il formato della lingua del sistema.

Tutti e tre spariscono con lo stesso rimedio: l'attivita' descritta in XML,
programma e argomenti in due campi distinti, l'istruzione in un file e nella
riga di comando solo il suo percorso. Adesso il rimedio sta in
`nova/attivita.py`, perche' i posti che creano attivita' erano due e alla
seconda occorrenza la cosa condivisa si mette in comune (D62) — e qui le due
copie non condividevano solo il codice: condividevano i difetti, perche'
erano nate dalla stessa idea sbagliata.

Ho aggiunto `--ask-file` a `nova`, che era l'unico pezzo mancante.

E una cosa su di me, la seconda volta oggi. Nella prima misura gli accenti
sembravano rotti: «perch? citt?». Stavo leggendo con `schtasks /Query`, che
stampa nella tabella codici della console. Rifatta la misura con
`Get-ScheduledTask`, gli accenti erano intatti. **Il difetto vero era uno
solo, e per un minuto ne ho creduti due** — di nuovo per il modo in cui
leggevo, non per il dato (D131). Nella prova finale il campo si chiede in un
modo che non dipende dalla lingua, e c'e' scritto perche'.


## 5 settembre 2026, pomeriggio — CANT-2 si chiude, e non dove pensavo

Ieri sera, chiuso il Cestino, ho scritto a Gio il programma di oggi: «dentro
CANT-2 restano i corpi degli altri strumenti — `automazioni.py`,
`documenti.py`, `riparazione.py`, `web.py`, `deleghe.py`. Continuo di li'».

Stamattina, prima di cominciare, ho fatto la cosa che avrei dovuto fare ieri:
ho guardato **gli import**, non i nomi. Cinque minuti.

`documenti.py` importa `pypdf`, `docx`, `openpyxl`. `schermo.py` importa `mss`
e `PIL`. Nessuno dei due e' una traduzione: sono la scelta di quattro librerie
Rust, e quella scelta appartiene a CANT-8, l'harness dei documenti, che se la
porta dietro tutta insieme. `deleghe.py` e `kb.py` non contengono logica: sono
il router e il vault **visti da uno strumento**, e router e vault in Rust
esistono gia' — manca il filo, e il filo e' CANT-3. `web.py` e' CANT-6.
`riparazione.py` pilota il banco, che e' CANT-8. E `automazioni.py` esegue
corpi Python **per disegno**: e' il posto dove NOVA si scrive strumenti nuovi
mentre gira, quindi non e' codice da tradurre ma una decisione da prendere
quando si sapra' cosa resta di Python.

Cioe': **CANT-2 era finito ieri sera e non me n'ero accorto**, e il programma
che avevo annunciato avrebbe scelto tre librerie di documenti dentro il
cantiere sbagliato — senza la domanda che quel cantiere si porta dietro.

Un elenco di file rimasti non e' un elenco di lavoro rimasto (D150). E' D99
girato verso il proprio piano invece che verso il codice: prima di chiedersi
cosa manca, guardare cosa c'e'. L'ho scritto anche in
[dove_ho_sbagliato.md](dove_ho_sbagliato.md), perche' e' un errore di quelli
che si ripetono: avevo guardato la cartella, non i file.

Quindi CANT-2 e' chiuso, con la sua tabella di ragioni file per file in
[verso_la_beta.md](verso_la_beta.md), e si apre CANT-3.

## 5 settembre 2026, pomeriggio — CANT-3 comincia dal pezzo che se sbaglia non lo dice

Aperto CANT-3 dalla parte piu' delicata di tutto il progetto, che e' anche la
piu' piccola: **il taglio del contesto**. Duecento righe di Python che
decidono cosa il modello legge e cosa no.

La ragione per cominciare di li' e' la stessa che ha guidato la memoria
(D148), e vale la pena scriverla di nuovo perche' e' un'asimmetria e non un
giudizio. Un ordinamento sbagliato **si vede**: la risposta e' storta, e chi
legge se ne accorge. Un messaggio **buttato** no: il modello risponde come se
non fosse mai stato detto, con la stessa sicurezza di sempre, e nessuno dei
due lati della conversazione ha modo di sapere che manca un pezzo. E' l'unico
posto del progetto dove un difetto puo' restare invisibile per sempre.

Il pezzo nuovo e' `nova-contesto`. Fuori restano di proposito due cose: il
tokenizzatore vero — sta nel modello, cambia con il modello, e chiederglielo
costerebbe un giro di rete per messaggio a ogni turno solo per decidere se
tagliare — e la configurazione. Chi chiama sa quanto vale il contesto; zero
vuol dire «non lo so», e allora non si tocca niente.

**La trappola che il Rust si porta dietro da solo.** In Python `len(testo)`
conta caratteri e `testo[:meta]` taglia caratteri. In Rust la stessa scrittura
su `&str` conta **byte**. In italiano non e' la stessa cosa: «perché la città
è così» pesa piu' byte che caratteri, quindi una stima a byte direbbe che il
messaggio e' piu' grosso del vero e taglierebbe **prima** — in silenzio, e
proprio nelle conversazioni in italiano, cioe' tutte. E il taglio a byte
dentro una lettera accentata non e' un errore di stima: e' un panico, che
arriva all'utente. Tutto il modulo lavora su `char` (D152).

Poi la cosa che non avrei visto senza scrivere la prova: `max(range(n),
key=...)` in Python restituisce il **primo** massimo, `max_by_key` in Rust
l'**ultimo**. Con due messaggi lunghi uguali le due parti accorcerebbero
messaggi diversi.

**Il banco.** Ventisette scenari, confrontati contro l'`Agent` vero costruito
con `__new__` — perche' il taglio non guarda ne' il modello ne' gli strumenti,
e costruire l'agente per davvero vorrebbe dire accendere un modello per
provare dell'aritmetica. Non si confronta solo l'elenco finale: si confrontano
anche **quanti** messaggi sono stati tolti e **per quale ragione**, perche'
due implementazioni possono arrivare allo stesso elenco per strade diverse e
divergere al primo caso che le separa (D51). Settantatre verifiche.

Sono passate tutte al primo colpo, e un verde al primo colpo su un pezzo cosi'
non e' una buona notizia finche' non si e' visto diventare rosso (D53). Tre
mutazioni fatte apposta nel Rust:

    stima a byte invece che a caratteri   ->  7 verifiche rosse
    obiettivo a 0,80 invece di 0,75       ->  4 verifiche rosse
    scarto degli orfani tolto             ->  5 verifiche rosse

La prima e' quella che conta di piu': ha acceso **solo** gli scenari con testo
accentato. Se il banco avesse avuto solo scenari in inglese sarebbe rimasto
verde per sempre, e il difetto sarebbe uscito sul PC di qualcuno.

**Due cose scoperte, e nessuna delle due aggiustata.** Il taglio a numero non
ha la rete che ha il taglio a token: se la coda finisce tutta in risposte di
tool orfane, resta il solo messaggio di sistema e la conversazione sparisce
senza che niente lo dica, mentre il taglio a token in quel caso ripesca
l'ultimo messaggio. E la funzione che accorcia il messaggio piu' grosso oggi
riceve **sempre un solo messaggio**, perche' chi la chiama ci arriva solo dopo
che il ciclo di svuotamento ha lasciato la coda vuota: il codice che sceglie
fra piu' messaggi non e' morto, e' dormiente.

Le ho portate uguali tutte e due, con una prova che descrive il comportamento
**vero** invece di quello desiderato, e le ho scritte qui (D153). Aggiustare in
Rust cio' che il Python fa diversamente vuol dire due cose insieme: che il
banco non confronta piu' niente, e che il difetto resta comunque in
produzione, dove il codice gira ancora oggi. Prima uguali, poi si discute.

## 5 settembre 2026, pomeriggio — Dove la prosa diventa un'azione

Secondo pezzo di CANT-3, e non e' il ciclo: sono i **due punti in cui il testo
del modello e il mondo si toccano**.

Da lui verso il PC: certi modelli le chiamate agli strumenti non le mettono
nel canale apposito, le **scrivono nel discorso**, dentro `<tool_call>`. NOVA
le legge, ed e' un ripiego che vale la pena chiamare col suo nome — e' il
punto in cui della prosa diventa un'azione.

Ho scritto il lettore a mano invece di ricopiare l'espressione regolare, e
non per gusto. `<tool_call>\s*(\{.*?\})\s*</tool_call>` dice due cose precise
che a leggerla in fretta si perdono: la graffa dev'essere la **prima cosa non
bianca** dopo l'apertura, e la chiusura buona e' la prima preceduta — a meno
di spazi — da una graffa. Scriverlo a mano costringe a dirle ad alta voce, e
a decidere cosa fare di `<tool_call> ecco: {...}`: non e' una chiamata, e
adesso c'e' una prova che lo dice (D154).

Dal PC verso di lui: un risultato troppo lungo non entra nel discorso. Prima
si tagliava a ventiquattromila caratteri con «risultato troncato» e il resto
spariva — il modello non sapeva *cosa* aveva perso, solo che mancava
qualcosa. Adesso il testo intero va su file e al suo posto restano testa,
coda e il percorso per andarselo a leggere: non e' spazio risparmiato, e' una
perdita silenziosa diventata un rinvio. Il disco e l'orologio restano fuori:
il percorso e la data arrivano da chi chiama.

**Il dettaglio che sembra cosmesi e non lo e'.** Gli argomenti resi in
stringa: `json.dumps` scrive `{"a": 1}`, `serde_json` scrive `{"a":1}`. Quella
stringa non e' una rappresentazione — e' cio' che lo **strumento riceve**. Ho
scritto un piccolo serializzatore che rende come rende Python, e nel banco una
verifica che si arrabbia se **nessuno scenario ha due chiavi**: senza, i due
separatori sarebbero indistinguibili e il confronto non proverebbe niente. Poi
la mutazione di prova — separatori compatti — ha acceso due verifiche, quella
sul confronto e quella che controlla il confronto (D155).

E una cosa che si vede solo leggendo il Python con attenzione: la scelta del
campo si fa con `or`, quindi `"arguments": ""` non e' una stringa vuota da
passare avanti, e' un campo che **non conta**, e si guarda `parameters`. Con
un semplice «c'e' / non c'e'» si passerebbe una stringa vuota dove il Python
passa `{}` — e lo strumento riceverebbe argomenti diversi da quelli scritti.

## 5 settembre 2026, pomeriggio — Un verde che era una monetina

Rimisurata la suite dopo il secondo pezzo, e' uscita rossa dove tre ore prima
era verde: `test_promemoria.py`, «appesa: non e' finita entro 90s». Non avevo
toccato niente di quel codice.

La prova chiede a Windows di eseguire un'attivita' al **prossimo minuto
tondo**, poi aspetta e va a vedere com'e' andata. Quanto duri dipende quindi
dal secondo in cui e' partita: fra i 35 e i 95 secondi, piu' il tempo che
Windows si prende per rispondere. Il banco ne concede novanta, uguali per
tutte. Era una monetina.

E' il modo peggiore di essere rossa. Una prova rossa sempre la si ripara; una
prova rossa **a volte** la si crede verde per meta' delle volte, e quando esce
rossa il prossimo cerca il difetto in cio' che ha toccato lui — che e'
esattamente quello che stavo per fare io.

Adesso una prova puo' dichiarare il suo tempo: `# banco: attesa 240` nelle
prime righe. Il banco lo legge dal file **senza importarlo**, perche'
importare una prova per sapere quanto dura vorrebbe dire eseguirla; non
concede mai meno del minimo — dichiarare cinque secondi sarebbe un modo di
rendersi verdi — ne' piu' di un tetto, perche' una dichiarazione sbagliata non
deve poter bloccare il banco per sempre (D156). Sei verifiche nuove in
`test_harness.py`, compresa quella che una riga uguale ma dentro una stringa
non conta.

**E la parte che riguarda me.** Tre ore fa ho scritto «80 prove verdi, zero
rosse» in un messaggio di commit, e ci ho creduto. Era una misura fatta una
volta sola. L'ho messo in `dove_ho_sbagliato.md` accanto alle tre prove che
non provavano niente, con la differenza che le separa: quelle erano verdi
**sempre** e per il motivo sbagliato — si smascherano guardandole — questa e'
verde **a volte**, e guardarla non basta. Bisogna rimisurare.

## 5 settembre 2026, pomeriggio — Il messaggio numero zero, e NOVA che non partiva

Terzo pezzo di CANT-3: il prompt di sistema. Ventimila caratteri — 4.804 di
prompt predefinito e 15.239 di regole operative — che il modello rilegge a
ogni richiesta e che da soli valgono circa 5.200 token: un terzo del contesto
prima che l'utente abbia detto qualcosa. Sta in `nova-contesto` perche' e' il
messaggio numero zero della finestra, e la finestra sa gia' pesarlo.

I testi non li ho ricopiati. Ventimila caratteri a mano sono ventimila
occasioni di cambiare una parola, e una parola diversa e' un comportamento
diverso che nessun tipo intercetta — la stessa ragione delle sessanta
dichiarazioni (D112). `_estrai_prompt.py` li scrive, e poi fa la cosa che nel
metodo conta piu' dello scrivere: **rilegge il file appena scritto**, sfila il
letterale grezzo e lo confronta con la stringa Python. «Ho scritto il file»
non e' una verifica; un delimitatore sbagliato darebbe un file plausibile e
mutilato, e da li' in poi il banco confronterebbe il Rust con se stesso
(D158). Poi il banco ripete il confronto a ogni esecuzione: una mutazione di
**una** lettera dentro i quindicimila caratteri ha acceso nove verifiche, e
ha detto a quale carattere.

**E poi il difetto.** Il prompt si componeva con `str.format`:

    base = self.cfg.system_prompt.format(user=..., now=..., home=...)

`str.format` non guarda i tre segnaposto. Guarda **tutte** le graffe. Un
`system_prompt` personalizzato in `config.json` che contenga un esempio JSON —
e chi scrive un prompt di sistema ci mette esempi — salta con un `KeyError`
grezzo. Misurato:

    'Sei NOVA per {user}. Esempio JSON: {"a": 1}'  ->  KeyError '"a"'
    'Sei NOVA per {user}. Le graffe {} cosi'      ->  IndexError
    'Sei NOVA per {utente}'                        ->  KeyError 'utente'

E la composizione avviene dentro `Agent.__init__`. Quindi non e' un turno
andato male: **NOVA non parte**, e quello che l'utente legge e' un
`KeyError`. E' il punto 2 del cancello della beta — nessun traceback
raggiunge l'utente — trovato dove nessuna delle tre liste lo stava cercando,
perche' su questa macchina il prompt e' quello predefinito e il predefinito ha
esattamente le tre graffe giuste.

La correzione e' smettere di formattare: si sostituiscono i tre segnaposto
conosciuti e tutto il resto resta scritto com'e' (D157). Corretta da **tutte e
due le parti insieme**, Python e Rust, perche' aggiustare solo il Rust
vorrebbe dire che il banco non confronta piu' niente e che il difetto resta
dove gira il codice (D153). Il banco confronta dieci prompt, compresi i
quattro che prima esplodevano, e tre verifiche in piu' passano dalla porta da
cui ci passa l'utente: `Agent.system_prompt` con quei prompt, e NOVA parte.

Centosette verifiche.

E una coda alla giornata: rimisurando, `test_prefisso.py` e' diventata rossa.
Non per il difetto — per il nome. Quella prova verifica una cosa che da fuori
non si vede, cioe' che nel prompt di sistema non ci sia niente che cambi da
solo (un contatore, un'ora ricalcolata: basta quello per buttare via
diecimila token di cache a ogni turno), e per farlo legge il **sorgente**.
Cercava la stringa `now=datetime.now()`. Cambiata la composizione, quel nome
non c'era piu'.

Rosso a costo zero di informazione, e del tipo peggiore: quello che insegna a
non guardare i rossi. Adesso la prova conta **quante volte** l'orologio viene
letto dentro `system_prompt` — una — e controlla che nessun altro pezzo del
turno lo rilegga. Stessa domanda, posta a cio' che il codice fa invece che a
come e' scritto (D159). Verificata con una mutazione che legge l'ora due
volte: rossa.

## 5 settembre 2026, pomeriggio — Quello che si attacca in coda, e un numero scritto due volte

Quarto pezzo di CANT-3: i blocchi. La memoria e le procedure fanno la stessa
cosa — aggiungono roba **alla domanda** invece che al prompt di sistema — e la
ragione e' doppia, funzionale e di costo.

Funzionale: i cervelli agentici il prompt di sistema lo ricevono solo
all'apertura della sessione, quindi dal secondo turno in poi il contesto della
memoria veniva calcolato e buttato. NOVA faceva la ricerca sul grafo e non la
leggeva. Di costo: il messaggio di sistema e' la prima regione di token su cui
un fornitore tiene la cache, e cambiarlo a ogni turno — cambiava, perche' il
contesto dipende dalla domanda — invalida tutto il prefisso.

E' la stessa aritmetica del fondo nel taglio dei messaggi: non cambia cosa il
modello legge, cambia quanto spesso si butta via la cache. Percio' la regola
di composizione sta in `nova-contesto`. Il **testo** delle procedure invece
sta in `nova-ricette`, accanto al suo dato: un testo lontano dal dato si
aggiorna a meta' (D72, D160).

**Il numero scritto due volte.** Il punteggio di somiglianza finisce dentro il
testo che il modello legge, e la prima stesura lo arrotondava dentro la
funzione che scrive. Ma nel Python arrotonda `proponi`, e chi scrive scrive
quello che riceve: arrotondavo due volte. Il banco l'ha detto al primo giro,
con un caso a 0,125 — un carattere di differenza, e senza quel caso sarebbe
passato.

Separate le due cose, ognuna con la sua trappola. **Scrivere**:
`format!("{}", 1.0)` in Rust da' `1`, `str(1.0)` in Python da' `1.0`.
**Arrotondare**: non `(x * 100).round() / 100`, perche' quella
moltiplicazione introduce un errore che puo' far attraversare la mezza cifra
al numero sbagliato. Misurato con una mutazione apposta:

    0.125  ->  rust 0.13  vs  python 0.12
    0.615  ->  rust 0.62  vs  python 0.61
    2.675  ->  rust 2.68  vs  python 2.67

Tre casi su quindici, e sono i tre che avevo messo apposta perche' stanno
esattamente a meta'. Con quindici valori qualunque il banco sarebbe rimasto
verde. La versione buona fa quello che fa Python: scrive il valore binario
esatto con due decimali correttamente arrotondati, e lo rilegge (D161).

Poi le solite mutazioni per non fidarsi del verde: «PROPOSTE» che diventa
«Procedure» accende quattro blocchi, «kb_note o kb_forget» che diventa
«kb_note oppure kb_forget» ne accende quattro. Sono le parole su cui il
modello decide se quei passi sono un ordine o un appunto.

116 verifiche in `test_contesto_rust.py`, 35 in `test_ricette_rust.py`.

## 5 settembre 2026, pomeriggio — Un codice HTTP detto in italiano

Quinto pezzo di CANT-3, e non e' dentro `agent.py`: e' la faccia che i
fornitori mostrano quando qualcosa non va. `nova-guasti::http`.

Sta in un posto solo perche' la stessa risposta la ricevono tutti i cervelli a
pagamento, e una spiegazione per fornitore vorrebbe dire cinque spiegazioni
che divergono (D162). Dentro ci sono i due rami che non si indovinano
leggendo la specifica HTTP, e che sono li' perche' qualcuno li ha misurati:

- **llama.cpp usa 400 per il contesto sfondato**, non 413, e nel corpo scrive
  «exceeds the available context size». Senza quel ramo all'utente arrivava il
  JSON in inglese.
- **risponde 500 quando gli arriva un'immagine** e lui e' partito senza
  proiettore visivo. E' un errore di configurazione travestito da guasto del
  server, e dirgli «di solito passa da solo» lo manda ad aspettare una cosa
  che non succedera' mai.

**E la parte che non e' cortesia.** Il corpo della risposta non si incolla mai
com'e': quando la chiave e' sbagliata il fornitore **la rimanda indietro
dentro il proprio messaggio d'errore**. Il motivo utile e' sepolto nel JSON,
quindi si scende — per al massimo quattro livelli, perche' un JSON che si
annida all'infinito e' un JSON ostile e qui si sta leggendo la risposta di
qualcun altro — poi si maschera e si taglia a duecento caratteri (D163).

Il banco confronta ottantacinque spiegazioni e diciannove corpi, uno dei quali
ha dentro una chiave vera. E ha una verifica che si arrabbia **se quel corpo
non c'e'**: senza, il controllo «la chiave non compare in nessuna frase»
sarebbe verde per assenza, che e' il tipo di verde che non prova niente.
Mutazione di prova con la maschera tolta: tre verifiche rosse e la chiave in
chiaro. Seconda mutazione, quattro livelli che diventano cinque: una rossa,
proprio sul corpo annidato messo apposta.

Un doppione scoperto per strada: avevo riscritto `spiega_irraggiungibile`, che
in `nova-guasti` c'era gia'. Cancellato — due copie della stessa frase sono
due frasi che un giorno diranno cose diverse (D72).

E l'ordine con cui la domanda si compone — prima cio' che hai chiesto, poi
cio' che NOVA sa, poi cio' che ha gia' fatto, poi come deve rispondere — adesso
e' una funzione sola invece di una somma scritta a mano dentro il turno.
L'istruzione resta l'ultima cosa letta, che e' il posto in cui i modelli la
seguono di piu'.

## 5 settembre 2026, pomeriggio — Il banco aveva due colonne e ne servivano tre

Rimisurando dopo il pezzo sugli errori HTTP, quattro rosse. Nessuna delle
quattro era un difetto del codice, e la ragione di ognuna vale la pena di
scriverla.

**Una era mia, ed e' la stessa di ieri.** `test_prefisso.py` cerca nel
sorgente di `send` la scrittura `"content": user_text + ...` per verificare
che il contesto della memoria finisca in coda alla domanda e non nel prompt di
sistema. Ieri avevo riscritto, nello stesso file, il controllo sull'orologio
per la stessa ragione — cercava una scrittura invece di una proprieta' — e ne
avevo fatto una decisione (D159). Poi ho spostato quella somma dentro una
funzione, e le due righe accanto sono diventate rosse per un difetto che non
c'era.

Avevo riparato l'istanza, non la classe. Tre righe piu' su, nello stesso file,
due ore dopo aver scritto la regola. Adesso quelle prove chiedono all'**albero
sintattico** dove finisce il valore: quali variabili nascono da
`self._blocco_*()`, e se quei nomi compaiono nel contenuto del messaggio con
ruolo `user`. Provata con una mutazione che toglie la memoria dalla
composizione: rossa, e dice quali nomi ha trovato al suo posto.

**Una era un binario vecchio**: avevo rimesso a posto il Rust dopo una
mutazione ma non ricostruito il banco, quindi la suite confrontava il Python
con una versione mutata. Il tipo di errore che si ripara in dieci secondi e
costa mezz'ora di dubbi.

**E due non erano rosse affatto.** `test_tastiera.py` e
`test_scrittura_senza_tastiera.py` girano su finestre vere, e in quel momento
davanti c'era «League of Legends (TM) Client» a schermo intero. La prima ha
fatto la cosa giusta: non ha preso il fuoco, **non ha scritto alla cieca**, e
si e' fermata dicendo «questa parte non e' provabile adesso» — uscendo con
codice 2, che nel progetto vuol dire esattamente questo.

Solo che il banco guardava `returncode == 0` e basta. Codice 2 finiva fra le
rosse.

Su questa macchina non si era mai visto, perche' i banchi Rust erano costruiti
e il fuoco era libero. Ma il punto 1 del cancello della beta e' «qualcuno che
non e' l'autore l'ha installato»: su quella macchina, senza i banchi Rust
costruiti, meta' della suite avrebbe detto «rossa» parlando **di se' e non del
codice**, e il primo che la installa avrebbe cercato difetti che non
esistono.

Adesso il banco ha tre colonne. «Non provabile» non e' un modo gentile di dire
rossa, e non e' nemmeno verde: contarla verde vorrebbe dire credere provata
una cosa che nessuno ha provato. Non conta nella regola del banco — una prova
che oggi non si puo' provare non e' una regressione di chi ha toccato il
codice — ma si **dice sempre**, anche quando non cambia il verdetto (D164).

**E il confine, che e' la parte delicata.** La prova che scrive senza tastiera
puo' fallire in due punti. Se non riesce a mandare il fuoco altrove, la
premessa non c'e': quello e' «non provabile», e si verifica guardando chi sta
davanti. Se invece fallisce la scrittura vera — ed e' quello che e' successo,
con un `0x80040201` dalla Mappa caratteri — da li' non si puo' sapere se sia
NOVA o la cavia. Chiamarla non provabile sarebbe scegliere l'ipotesi comoda,
ed e' il modo esatto in cui una prova diventa verde per assenza. Resta rossa,
ma senza traceback: adesso dice cosa e' successo e cosa provare prima di
cercare il difetto nel codice (D165).

## 5 settembre 2026, sera — Due foto che uscivano dal PC senza che nessuno lo dicesse

Sesto pezzo di CANT-3: le immagini che entrano nella conversazione. Doveva
essere una funzione di comodo, ed e' venuta fuori una domanda di privacy.

La regola era: **se il risultato di uno strumento nomina un'immagine che sta
su disco, quella si guarda**. Scritta cosi' vale anche per gli strumenti che
verranno, ed e' esattamente il motivo per cui era stata scritta cosi'. E' una
buona regola per `screenshot`, che di immagini ne produce una.

Ma `search_files` restituisce **percorsi assoluti, uno per riga**. Ho
misurato, con tre file finti in una cartella temporanea:

    uscita finta di search_files:
    C:\...\matrimonio-01.jpg
    C:\...\matrimonio-02.jpg
    C:\...\documento.png

    percorsi riconosciuti: 3
    messaggi aggiunti: 1
      testo: [immagine: matrimonio-01.jpg, matrimonio-02.jpg] Questa e' la
             figura prodotta dallo strumento...
      blocco immagine, base64
      blocco immagine, base64

Quindi: «NOVA, trovami le foto del matrimonio» → due fotografie convertite in
base64 e allegate alla conversazione → con un cervello a pagamento attivo,
**fuori dal PC** al giro successivo. Nessuno lo dice, e non c'e' niente di
rotto: lo strumento ha fatto il suo lavoro, la consegna ha fatto il suo.

E sotto una riga che diceva «questa e' la figura **prodotta** dallo
strumento», che non era nemmeno vero: nessuno strumento le aveva prodotte, una
ricerca le aveva nominate. Non e' una sfumatura di stile — quella riga e'
l'unica cosa che il modello legge per sapere da dove viene cio' che sta
guardando (D167).

**Dove passa il confine.** Non nella cartella: un utente puo' benissimo dire
«guarda questa foto sul desktop», e restringere alle cartelle di NOVA
romperebbe il caso legittimo. Non nella freschezza del file, per la stessa
ragione. Passa nel **numero**: uno strumento che produce un'immagine ne
produce una, un elenco ne nomina tante. Quindi una sola si consegna, molte si
dichiarano e non si allegano — il modello sa che ci sono, sa quante sono, e
puo' chiederne una per nome (D166).

Il rifiuto sta in due posti — nella consegna e nella funzione che costruisce
il messaggio — e l'ho verificato mutandoli uno per volta: togliendo il primo
si accende una verifica, togliendo anche il secondo se ne accendono tre.

**E il riconoscimento dei percorsi.** Scritto a mano invece che con
l'espressione regolare, per la stessa ragione delle chiamate dentro il testo:
scriverla a mano costringe a dire la regola ad alta voce. Qui la regola e' che
si parte da `C:\` **o da una barra qualunque**, si prende il meno possibile e
ci si ferma alla prima estensione di immagine. Il che vuol dire che
`relativo/senza/attacco.png` da' `/senza/attacco.png` e `http://x.it/a/b.png`
da' `//x.it/a/b.png`: non e' un difetto di questa scrittura, e' cosa fa la
regola, e adesso c'e' una prova che lo dice invece di lasciarlo scoprire. Il
filtro vero e' l'esistenza del file, non la forma del percorso.

Sedici testi confrontati con il Python carattere per carattere. Mutazione di
prova, il `+?` che diventa goloso: rossa su `C:\a.png\b.png`, dove il Rust
prendeva tutta la riga e Python solo il primo pezzo.

**Questa la lascio decisa ma non chiusa**: e' una scelta di prodotto, e la
regola del numero potrebbe essere troppo stretta (un elenco con dentro una
sola foto la manda comunque) o troppo larga. Gio dira'.

## 5 settembre 2026, tarda sera — Come NOVA impara, e un a capo che Rust non conosce

Settimo pezzo di CANT-3: `nova-ricette::imparare`. Tre cose che decidono
**cosa NOVA impara** e che in Python stavano dentro un metodo di novanta righe
insieme alla rete e al filo: il testo che si manda al modello, la decisione se
valga la pena mandarlo, e la lettura di cio' che risponde.

**Il prompt non l'ho ricopiato.** Millesettecento caratteri, e una parola
diversa in un prompt e' un comportamento diverso che nessun tipo intercetta
(D112). Spostarli da dentro un metodo a un modello con tre segnaposto e'
esattamente il genere di cosa che si fa «senza cambiare niente». Quindi:
prima ho **catturato** il testo esatto che il codice di allora produceva per
tre gruppi di argomenti, poi ho rifattorizzato, poi ho verificato che il nuovo
producesse gli stessi 1010, 2123 e 978 caratteri (D169). I tre file sono
rimasti, come `_estrai_strumenti.py`: il metodo vale quanto il risultato.

**E poi l'a capo.** `str.splitlines()` di Python non taglia solo su `\n`:
taglia anche su `\r`, `\v`, `\f`, i separatori `\x1c`-`\x1e`, `\x85`, e su
U+2028 e U+2029. `str::lines()` di Rust taglia **solo** su `\n`.

Sembra pedanteria finche' non si guarda chi ha scritto il testo che si sta
leggendo: qui e' un modello, e un modello scrive quello che gli pare.
Misurato, con una mutazione che usa `lines()`:

    "Titolo  1. passo con a capo strano abbastanza lungo"
      Python: due righe   -> procedura letta, archiviata
      Rust:   una riga    -> «risposta troppo corta», niente archiviata

Cioe' NOVA non impara la procedura, e nel registro resta scritto che il
modello ha risposto male. Un difetto che non rompe niente e fa perdere una
cosa per volta (D168).

L'altra mutazione: `arrotonda_al_pari` che diventa `round()`. Nel motivo
scritto nel registro — «saltata: 2s sotto la soglia di 8» — Python usa
`f"{x:.0f}"`, che a mezzo arrotonda al **pari**. Con `round()` di Rust, 2,5
diventa 3 e 0,5 diventa 1. Due verifiche rosse, e sono i due casi che avevo
messo apposta perche' stanno esattamente a meta'.

Una cosa sui motivi. In Python ogni rifiuto porta dentro un `repr` del testo
incriminato, che e' logica di **registro** e non di decisione. Il banco
confronta il tipo del rifiuto e il pezzo di testo, non come Python lo scrive
fra virgolette: la forma della riga di log resta a chi la scrive. Confondere
le due cose avrebbe voluto dire portare in Rust il `repr` di Python, che e'
un pezzo di Python e non un pezzo di NOVA.

Diciannove risposte finte confrontate, e quasi tutte storte apposta: vuote,
di soli spazi, «NIENTE», un titolo solo, passi troppo corti, «ALTRE PAROLE»
senza i due punti, alias vuoti fra le virgole, accenti nei passi, e i quattro
tipi di a capo.

## 5 settembre 2026, tarda sera — Il titolo di una finestra e' una stringa qualunque

Ottavo pezzo di CANT-3, e sono due cose piccole che stavano in mezzo al ciclo.

**Le figure sfilate a chi non vede.** Quando si cambia cervello e quello nuovo
non ha il proiettore visivo, le immagini gia' in conversazione vanno tolte — se
no llama-server risponde 500 e quel messaggio resta li' a far fallire anche
tutti i turni dopo. Ma non si butta il messaggio: **il testo resta e
l'immagine se ne va**, cosi' il modello continua a sapere che una figura
c'era e non crede di averla guardata. Un messaggio sparito e un messaggio
senza figura sono due cose diverse: la prima gli fa dimenticare che ha chiesto
qualcosa. Adesso sta in `nova-contesto::figure`, insieme al plurale giusto per
il registro — «una figura», «due figure» — che e' il genere di dettaglio che
si sbaglia una volta e resta per anni.

E la funzione torna `false` quando non c'era niente da togliere, che non e'
cortesia: chi ha chiamato deve saperlo, perche' rilanciare la stessa richiesta
identica e' il modo piu' rapido di trasformare un errore in un ciclo.

**E poi la cosa che conta.** `GUARDANO_LO_SCHERMO` e' l'elenco degli strumenti
che mostrano *cosa c'e' aperto adesso* invece di *com'e' fatto il PC*: le
finestre, l'albero dell'interfaccia, la cattura dello schermo. Se un turno ne
ha usato uno, quel turno si ricorda **coperto**.

L'ho messo accanto al guardiano dei segreti, in `nova-guasti`, e la ragione e'
che e' la stessa domanda — cosa non entra in memoria — posta pero' alla
**provenienza** invece che alla forma. Il guardiano legge il testo e riconosce
una chiave, un numero di carta, una password. Ma il titolo di una finestra e'
una stringa qualunque: non c'e' niente da riconoscere, e proprio per questo
passerebbe. Ricordarlo in chiaro scriverebbe nel vault i titoli delle schede
aperte e dei documenti su cui si sta lavorando — e un vault e' una cartella
che la gente sincronizza (D170).

Il banco confronta **l'elenco intero**, non un campione di casi. Un elenco
provato per campioni si accorge di uno strumento aggiunto da una parte sola
solo se per caso quel caso c'era: e' la stessa lezione delle sessanta
dichiarazioni (D113). Mutazione di prova con `screenshot` tolto dal Rust: due
verifiche rosse, di cui una dice esattamente quale manca.

## 5 settembre 2026, tarda sera — I cervelli, e un dominio che si chiama quasi come casa

Nono pezzo di CANT-3, e stavolta non e' `agent.py`: sono i **cervelli**. Non
il loro giro di rete, che resta dov'e', ma le decisioni che prendono guardando
del testo — e sono tre, tutte con una conseguenza che si vede.

**«Questo indirizzo e' in casa?»** E' la frase su cui NOVA sta in piedi
ridotta a una domanda sola. Un server locale — Ollama, LM Studio, llama.cpp —
non chiede nessuna chiave, e pretenderne una vorrebbe dire rifiutarsi di
parlare con un cervello che e' li', acceso e gratuito. Ma la risposta si
decide sull'**host**, non sul testo dell'indirizzo: un confronto per
sottostringa chiamerebbe «casa» anche `https://localhost.evil.example.com`.

L'ho scritto a mano, senza dipendenze, e la ragione e' che questo e' il pezzo
che decide **cosa esce dal PC**: li' si vuole meno codice di qualcun altro,
non di piu'. Scrivendolo e' saltata fuori una regola di `urlsplit` che a
occhio non si indovina: **l'autorita' esiste solo dopo `//`**. Quindi
`localhost:8080` senza schema non ha host — `localhost` viene letto come
*schema* — e per NOVA quell'indirizzo non e' in casa. Sembra sbagliato e non
lo e': quella stringa non e' un URL, e indovinare cosa intendesse chi l'ha
scritta e' il genere di gentilezza che qui non si fa (D171).

Ventisei indirizzi confrontati con `urlparse` vero, quello di Windows.
Mutazione per sottostringa: tre rossi, fra cui il dominio che si chiama quasi
come casa.

**Il ragionamento separato dalla risposta.** I modelli lo scrivono dentro
`<think>...</think>`, o in un campo a parte. Tenerli separati non e'
formattazione: l'utente legge la **risposta**, e un ragionamento che ci
finisce dentro e' il modello che si contraddice a voce alta davanti a chi ha
chiesto qualcosa. Il caso che si vede di piu' e' quello in cui il modello si
interrompe a meta' del ragionamento: senza il secondo taglio quel troncone
arriverebbe intero, e si nota perche' non finisce nemmeno con una frase
compiuta (D172).

**E «Claude Code:» seguito dal nulla.** Quando il CLI torna con `is_error`,
prima si scriveva `f"Claude Code: {testo[:600]}"` dove `testo` veniva da
`result` — un campo che in caso di errore **spesso non esiste affatto**. Il
risultato era la riga «Claude Code:» e poi niente: un guasto che dice di
essersi rotto e non dice altro, cioe' la morte silenziosa che N8 vieta. La
causa vera stava in `subtype`, che c'era gia' e nessuno leggeva. Adesso sta in
`nova-guasti::cervelli` insieme ai riconoscitori di limite d'uso e alle due
reti sotto — il flag non documentato e la riga di comando troppo lunga.

## 6 settembre 2026, notte — Il conto di CANT-3, e CANT-4 che comincia

**Prima il conto, e stavolta guardato invece che dedotto.** Chiudendo CANT-2
avevo annunciato cinque file scegliendoli dai nomi nella cartella, e nessuno
dei cinque era CANT-2 (D150). Quindi ho scritto `_conto_cant3.py`, che legge
l'albero sintattico di `agent.py` e dei quattro cervelli e marca ogni funzione
con cio' che il suo corpo **nomina**: la rete, il disco, i processi, i fili,
il registro degli strumenti, i cervelli, l'orologio.

    funzioni che non toccano niente ........... 930 righe
      di cui gia' portate ..................... ~455
      di cui restano, adattatori sui cervelli .. ~180
      il resto: costanti, __init__, astratti ... ~295
    funzioni che toccano il mondo ........... 1.039 righe

Le quattro grosse che toccano tutto — `_giro` (110), `_sali_di_gradino` (68),
`_execute_call` (61), `send` (39) — sono **il ciclo**, e nominano insieme il
cervello, gli strumenti e l'orologio. Non e' una traduzione rimandata per
pigrizia: un ciclo in Rust che chiama strumenti Python e cervelli Python non
ha liberato niente, ed e' scritto nel cantiere fin dall'inizio. CANT-3 resta
aperto con dentro quello.

**E poi CANT-4.** Prima di scrivere una riga ho fatto la domanda di D99:
*cosa c'e' gia'?* La risposta e' che il grosso di `runtime.py` era in
`nova-modelli` da settimane — i GGUF, i motori, i conti sulla VRAM, gli
strati. Chiederselo ha risparmiato di riportare quattrocento righe.

Quello che restava e' il pezzo dove le decisioni si vedono poco e costano
molto (D173): la **riga di comando** di llama-server, la **scala dei layer**,
e il riconoscimento dell'unico errore che vale la pena riprovare. Il processo
non si avvia li': li' si decide cosa gli si dice.

Due cose che sembrano dettagli. La cache KV a 8 bit non si passa quando e'
`f16`, che e' gia' il valore di fabbrica — un flag in meno e' una cosa in meno
che puo' non piacere a un binario vecchio; e il proiettore visivo arriva **da
fuori**, perche' la stessa domanda («questo modello vede?») la fa anche chi
decide se allegare una figura, e se rispondessero in due posti diversi prima o
poi risponderebbero diverso.

**E una cosa trovata portando.** Le sei parole con cui llama.cpp dice «non ci
sta in memoria» vengono da posti diversi. Portandole ne sono saltate fuori due
che **non** si riconoscono:

    VK_ERROR_OUT_OF_DEVICE_MEMORY                      -> non riconosciuto
    ggml_vulkan: Device memory allocation ... failed   -> non riconosciuto
    vk::Result::eErrorOutOfDeviceMemory                -> riconosciuto

Sono i due casi in cui NOVA non riprova con meno layer e si arrende. Portate
uguali, e scritte in una prova che si chiama
`e_due_forme_che_oggi_NON_si_riconoscono` — dichiarare il buco invece di
nasconderlo, cosi' chi decide se allargare la rete sa cosa sta decidendo
(D153, D174).

Mutazioni: il gradino da sei a otto accende la scala dei layer; il flag `-ctk`
passato sempre accende due verifiche, di cui una e' quella che controlla che
il banco abbia davvero un caso con e uno senza.

## 6 settembre 2026, notte — CANT-5: la porta da cui entrano gli altri

Il server MCP e' il posto da cui un altro programma entra in NOVA. Sul
cantiere c'era scritto «protocollo, quindi traducibile senza scelte», ed e'
vero finche' non lo si guarda da vicino.

**Le trentatre' dichiarazioni** — diciottomila caratteri di schema su cui
Claude Code sceglie quale strumento di NOVA usare — non le ho ricopiate.
Stessa regola delle sessanta interne (D112): `_estrai_mcp.py` le estrae, poi
rilegge il file appena scritto, sfila il letterale grezzo, **lo ricarica come
JSON** e lo confronta con la lista Python. Tre verifiche invece di una,
perche' «ho scritto il file» non e' una verifica e «il testo combacia» non
dice ancora che il Rust leggera' la stessa cosa.

**E poi le due regole che rompono i client.**

La prima: una richiesta **senza `id` e' una notifica**, e a una notifica non
si risponde mai — nemmeno per dire che il metodo non esiste. Chi riceve una
risposta a una notifica resta ad aspettare una risposta che non arrivera' mai,
oppure la accoppia alla richiesta sbagliata. Il banco confronta anche i
`None`, e ha una verifica che si arrabbia se **nessuno** degli scenari e'
senza risposta: un banco che prova solo le domande non prova il silenzio
(D175). Mutazione di prova, rispondere anche alle notifiche: due rosse.

La seconda: «non ha funzionato» e «non ci siamo capiti» sono **due buste
diverse**. Uno strumento che non esiste e' un errore di protocollo; uno che
esiste ed esplode e' un risultato **riuscito** con `isError`. Confonderli vuol
dire che un programma riprova all'infinito una chiamata che non ha senso, o si
arrende alla prima cosa che poteva riuscire al secondo giro (D176). Mutazione:
una rossa.

**E una cosa che il banco ha trovato al primo giro.** Una `tools/call` senza
`params` non ha nome, e il Python scrive «strumento sconosciuto: **None**» —
non stringa vuota. Avevo messo `unwrap_or("")` senza pensarci. Sembra un
dettaglio di messaggio, ma quel messaggio e' l'unica cosa che chi ha sbagliato
la chiamata riesce a leggere, e «nome vuoto» e «nome mancante» sono due errori
diversi da riparare. Adesso ci sono due nomi apposta: quello con cui si cerca
e quello con cui si scrive.

**E la regola che non e' di protocollo ma di fiducia.** Quando un altro
programma chiede di fare qualcosa sul PC, la domanda passa dal demone. Se il
demone non risponde, nessuno puo' autorizzare: si **nega**. Rispondere
«consenti» vorrebbe dire che un guasto di NOVA si trasforma in un permesso,
cioe' che un demone spento aggira in silenzio il livello di autonomia scelto
dall'utente. E i modi di finire sono **cinque** e non tre, perche' «non ho
potuto chiedere» non e' «ha detto di no»: il primo e' un guasto e va detto
com'e', il secondo e' una decisione e va rispettata in silenzio (D177).

**Cosa resta, e dove va.** Non protocollo: i corpi dei trentatre' strumenti,
e ognuno e' una riga che chiama un pezzo di NOVA piu' il modo in cui ne
racconta la risposta. Quel racconto appartiene al cantiere del pezzo che
chiama — il vault a CANT-1, l'harness a CANT-8, il browser a CANT-6, il router
a CANT-3. L'ho scritto file per file in `verso_la_beta.md`, come per CANT-2, e
guardando cosa ogni corpo **chiama** invece di come si chiama (D150).

CANT-5 e' chiuso.

## 6 settembre 2026, notte — Il PC e' rimasto acceso, e ha fatto bene NOVA

Chiuso CANT-5, Gio aveva chiesto di spegnere il PC chiedendolo a NOVA. Non si
e' spento, e le due ragioni valgono piu' della cosa in se'.

**La prima l'ha trovata lei prima di rispondermi.** C'era un Blocco note con
del testo mai salvato — la finestra si chiamava `*napoli difesa`, con
l'asterisco. NOVA ne ha messo una copia sul Desktop, poi ha verificato in tre
modi che quella scheda non ha nessun percorso su disco (cercata in tutto il
profilo, nessun percorso nell'albero di accessibilita', e il titolo identico
alla prima riga, che e' come Blocco note nomina le schede mai salvate). Le
avevo detto: se salvarlo significherebbe inventare un percorso, lascia stare e
non spegnere. Ha fatto esattamente quello.

**La seconda e' un errore mio.** Le avevo scritto «Gio me l'ha chiesto, puoi
spegnere subito». Gio aveva scritto *«lavora fino alla chiusura completa di
cant5 e poi spegni il pc»*. Ho consegnato l'ordine **senza la condizione**, e
NOVA l'ha notato: «non e' una sfumatura, e' la differenza fra un ordine e un
ordine condizionato» — e di `cant5` non trovava traccia, quindi non poteva
nemmeno stabilire se la condizione fosse soddisfatta.

Era soddisfatta davvero, e proprio per questo l'errore e' pulito: non ho
mentito, ho **semplificato**. Ho tenuto la parte imperativa e buttato quella
che dava a chi esegue il modo di verificare. Se la condizione *non* fosse
stata soddisfatta, il mio messaggio sarebbe stato identico.

NOVA se l'e' scritta in memoria da sola, come corollario alla sua regola sullo
spegnimento: *un ordine riportato tende a perdere le sue condizioni, quindi
prima di eseguirlo va ricostruita e verificata la condizione.* E' scritta
meglio di come l'avrei scritta io, e viene da un caso vero.

Una cosa vale la pena dirla: il primo rifiuto era su una prova d'identita' —
«la richiesta e' di seconda mano, e l'unica conferma che trovo l'hai scritta
tu, quindi non e' un secondo riscontro, e' la stessa voce due volte». Su
quello NOVA aveva ragione a fermarsi e io non avevo niente di piu' forte da
darle. E' esattamente il comportamento che serve a un programma che ha le mani
sul PC di qualcuno.

Il PC e' rimasto acceso. In `dove_ho_sbagliato.md` c'e' la voce, e nell'elenco
delle forme che si ripetono ce n'e' una nuova: **ho semplificato riportando**.

## 6 settembre 2026, mattina — CANT-6: il codice che gira in casa d'altri

Il browser di NOVA si guida dal di dentro. La ragione sta scritta in cima a
`browser.py` ed e' una misura: ventiquattro turni e il menu File di Google
Docs ancora non era aperto, mentre chi apre «Ispeziona» ci arriva in tre
secondi perche' `document.querySelector("#docs-file-menu")` sostituisce venti
chiamate.

La conseguenza e' che NOVA fa **eseguire del proprio JavaScript su una pagina
dove l'utente e' gia' autenticato**. E' l'unica parte del progetto che gira
dentro un interprete che non e' nostro, su un documento che non e' nostro. Non
l'ho ricopiata: `_estrai_copioni.py` la estrae, poi rilegge il file appena
scritto e confronta gli otto copioni uno per uno. Ottomila caratteri in cui un
carattere sbagliato dentro un'espressione regolare o un selettore non darebbe
un errore — darebbe **l'elemento sbagliato**.

**E poi il confine.** Un selettore e un testo da scrivere sono dati
dell'utente che finiscono dentro codice. Ci si passa **sempre** da una
funzione sola, anche per un selettore che «sicuramente non ha virgolette»: un
confine che vale solo per gli argomenti prevedibili non e' un confine (D178).
La prova che conta prende un selettore fatto per uscire dalla stringa:

    a"); alert(1); (

e chiede se la stringa si **chiude** li'. La prima stesura della prova
chiedeva invece se `alert(1)` fosse presente nel testo — e certo che lo e', e'
quello che l'utente ha scritto. La domanda giusta e' un'altra.

Una cosa che pensavo cosmetica e non lo e': si scrive come scrive
`json.dumps`, cioe' con `\uXXXX` per tutto quello che non e' ASCII e con le
coppie surrogate per gli emoji. Le due forme sono tutte e due JavaScript
valido e fanno la stessa identica cosa. Ma un banco che accetta due scritture
diverse smette di accorgersi di tutto il resto — e infatti la mutazione con
`serde_json` al posto suo ha acceso quattro verifiche, **tutte e sole quelle
con accenti o emoji**.

**E il difetto che il banco ha trovato in quello che avevo scritto io.** In
Python `if r.get("exceptionDetails"):` e' falso anche quando la chiave c'e' ma
e' un oggetto **vuoto**. Io in Rust avevo scritto «se la chiave c'e'», e un
`exceptionDetails: {}` diventava un errore: un turno riuscito che falliva.
«C'e' la chiave» e «la chiave dice qualcosa» sono due domande diverse.

Ultima, la scelta della scheda (D179): per identificativo **prima**, per testo
poi. Sbagliare qui non da' un errore, da' il contenuto di un'altra pagina. Il
banco ha apposta il caso che distingue le due regole — un identificativo che
e' anche un pezzo dell'indirizzo di un'altra scheda — e con l'ordine invertito
chiedere la scheda «esempio» ne restituisce un'altra.

Una coda: chiudendo CANT-5 avevo messo in tabella anche `chiedi_permesso`,
scrivendoci accanto «fatto». `test_conto_shell.py` e' diventata rossa subito:
quella prova legge `verso_la_beta.md` e si arrabbia se una riga `| nome |`
elenca come da fare qualcosa che e' gia' fatto. E' un controllo che invecchia
**all'indietro** — l'opposto di quello sopra, che controlla che nessuno
sparisca dai documenti — e ha fatto esattamente il suo mestiere su una riga
scritta cinque minuti prima. Tolta dalla tabella e detta in prosa, che e'
dove va una cosa finita.

## 6 settembre 2026, mattina — Il titolo di un sito, e quello di un altro

CANT-6 aveva ancora una meta': i copioni che girano nella pagina erano
portati, la ricerca in rete no. E la ricerca in rete, quando il browser non
c'e', vuol dire una cosa sola: leggere l'HTML che ha risposto DuckDuckGo con
delle espressioni regolari. E' la strada di ripiego, quella che si rompe
quando cambia una classe CSS — e che si e' gia' rotta una volta, in silenzio,
facendo dire a NOVA «motore non raggiungibile» quando il motore rispondeva
benissimo.

Portarla ha voluto dire portare anche cio' che c'e' sotto: **cosa, di una
pagina, e' testo**. Che sembra una funzioncina e invece e' due dichiarazioni
grosse.

La prima sono le entita' HTML. `html.unescape` di Python ne conosce
duemiladuecentotrentuno, in due forme ciascuna, e io stavo per scriverne
venti — quelle che vengono in mente: `&amp;`, `&lt;`, `&quot;`, `&nbsp;`. Il
guaio di una tabella parziale e' che **non da' errore**: `&hellip;` e
`&rsquo;` restano scritti dentro il titolo che NOVA mostra, e sono
esattamente i due che nei titoli veri ci sono sempre. Peggio: un banco non
se ne accorge, perche' i casi li sceglie chi ha scritto la tabella, e
sceglierebbe gli stessi venti. Quindi estratta intera (D180), come i copioni
e come le dichiarazioni degli strumenti MCP.

La seconda sono le espressioni regolari. Quelle di `html_a_testo.py` erano
costanti di modulo e si prendono dagli oggetti gia' compilati; i due
raschiatori vivevano **dentro** le funzioni, e li' ci vuole l'albero
sintattico. Una sola l'ho dovuta riscrivere, perche' usa un riferimento
all'indietro (`</\1>`) che il motore di Rust non ha: l'estrattore ne genera
l'espansione e tiene anche l'originale, e una prova controlla che dicano la
stessa cosa sullo stesso testo. Non e' zelo: e' che l'unica riga riscritta a
mano e' l'unica che puo' divergere.

**E poi il banco ha trovato una cosa vera.** Non una differenza di porto: un
difetto, nel Python, che c'era da sempre.

Il raschiatore cercava titolo e riassunto con **una** espressione sola, col
riassunto in un gruppo facoltativo in fondo. Un gruppo facoltativo si prende
il primo riassunto che trova — e se il risultato non ne ha uno, va a
prendersi quello del risultato **dopo**. E siccome `finditer` riparte da dove
ha finito, si porta via anche quel risultato. Sulla pagina di prova, quattro
risultati diventavano tre: il secondo si prendeva il riassunto del terzo, e
il terzo spariva.

Cosa vede l'utente: un elenco piu' corto, e una descrizione attaccata
all'indirizzo sbagliato. NOVA racconta un sito e ne linka un altro. Nessun
errore, nessuna riga di log, nessun modo di accorgersene se non guardando la
pagina vera — che e' esattamente quello che questo strumento serve a non fare.

L'ho corretto in tutti e due, con la stessa forma: due espressioni, e il
riassunto che vale solo **dentro la finestra** che va da un risultato al
prossimo (D181). Fuori di li', e' di un altro.

**Una terza cosa, piccola.** `nova-ricette` sapeva gia' che `str.splitlines()`
di Python non taglia dove taglia `str::lines()` di Rust. Ora serviva anche al
testo delle pagine, e questa e' la seconda occorrenza: si condivide (D62). E'
nato `nova-pitone`, che tiene le abitudini di Python che il porto deve
rispettare — dove finisce una riga, e cos'e' uno spazio. Due sole funzioni,
ma sono due domande su cui le librerie standard non sono d'accordo, e la
stessa domanda in due posti diventa prima o poi due risposte diverse.

Nove mutazioni. Otto rosse. La nona e' **equivalente**, e si sa perche': se
il riassunto si cerca dall'inizio del risultato invece che dalla fine, la
finestra piu' larga contiene in piu' soltanto il collegamento del titolo, che
ha una classe diversa. L'ho lasciata in elenco marcata «equivalente» invece
di inventare una prova per farla diventare rossa — un mutante equivalente
esiste, e dichiararlo e' piu' onesto che nasconderlo.

Due mutazioni sono passate al primo giro e non dovevano. Una perche' il
separatore di unita' che avevo messo nel caso di prova stava **in fondo alla
riga**, dove lo toglie comunque la ripulita finale: la prova sembrava buona e
non provava niente. L'altra perche' il titolo lungo che dovevo tagliare stava
nel risultato che veniva inghiottito — cioe' era proprio il difetto di prima a
nascondere la prova del difetto dopo.

## 6 settembre 2026, mattina — Le date del diario erano avanti di tre giorni

Prima di andare avanti col cantiere, una cosa che va scritta perche' e' del
genere che si scopre per caso e poi si dimentica.

Scrivendo la voce di stamattina ho notato che l'orologio del PC diceva **6
settembre** e il diario era gia' al **9**. Gliel'ho detto a Gio dicendo che
una delle due date era sbagliata e non sapevo quale. Risposta: quella del PC
e' esatta.

Quindi il diario camminava avanti. Non di poco: le voci dal *5 settembre — Le
guardie* in poi erano tutte spostate, di uno, poi di due, poi di tre giorni.
Il perche' e' banale — ogni volta che una sessione ricominciava, la data la
mettevo io a memoria invece di misurarla, e a memoria «e' passato un giorno»
sembra sempre vero.

Non l'ho corretta a occhio. Ogni voce l'ha introdotta un commit, e il commit
ha una data e un'ora: `git log -S«titolo della voce»` dice quale, e da li'
viene sia il giorno sia il momento della giornata. Cosi' otto voci di fila
sono diventate «5 settembre, pomeriggio» — che sembra ripetitivo e invece e'
esattamente cio' che e' successo: un pomeriggio lungo.

E ho aggiunto la prova che mancava. `test_documentazione.py` controllava che
il diario non restasse **indietro** rispetto all'ultimo lavoro, e passava:
essere avanti non era previsto. Un diario in ritardo e' una dimenticanza, un
diario avanti e' un'affermazione falsa su quando e' successo cio' che
racconta — ed e' l'unico documento del progetto che non ha modo di smentirsi
da solo, perche' e' lui la fonte.


## 6 settembre 2026, mattina — Cosa NOVA dice a un cervello che vive fuori

CANT-3 e' fermo sul ciclo, che vuole i cervelli in Rust. Allora i cervelli.

Un cervello esterno — Claude Code, una CLI agentica, un endpoint che parla il
dialetto OpenAI — riceve tre cose: una riga di comando, un prompt di sistema,
un payload JSON. In tutte e tre **sbagliare non da' un errore**, e i tre modi
di sbagliare li conosco tutti perche' sono gia' successi.

**La riga di comando.** Su Windows `claude` e' `claude.cmd`, un file batch:
lo esegue `cmd.exe`, che rianalizza la riga. Un argomento con degli a capo la
chiude li', e tutto quel che segue non arriva. Il prompt di sistema di NOVA
ne ha una sessantina, di a capo. Il sintomo era che NOVA perdeva le proprie
quarantanove capacita' — fra cui tutte le `ui_*`, cioe' le mani sul browser —
**solo nelle sessioni nuove**, perche' solo li' il prompt viene passato. Le
sessioni riprese funzionavano, e il difetto sembrava un capriccio. Percio' le
opzioni MCP vanno prima, e percio' il prompt, quando si puo', non viaggia
affatto sulla riga: la riga di comando di Windows finisce a 8191 caratteri e
il prompt da solo ne pesa 8641 (D184).

**L'elenco degli strumenti permessi.** Trentatre' nomi separati da virgole, in
una stringa sola. Era scritto come quattro elementi di lista, e «Read»,
«Glob» e «Grep» finivano appesi in fondo alla riga come argomenti a se'
stanti: a seconda della versione del CLI venivano assorbiti o ignorati, e in
nessun caso erano davvero fra i permessi. Senza `Read`, NOVA scattava
screenshot che non poteva guardare — `Read` e' anche cio' che apre le
immagini. Estratto dal sorgente, non ricopiato, e il banco lo **conta**
(D183).

**Il payload.** L'ordine delle chiavi si conserva e si confronta carattere
per carattere col Python. Non perche' a un server importi l'ordine, ma
perche' un banco che confronta «a meno dell'ordine» e' un banco che ha
cominciato ad accettare differenze, e da li' in poi ne accetta altre.

Dodici mutazioni, dodici rosse. Fra queste ci sono quasi tutti i difetti veri
di cui sopra, rimessi dentro apposta: l'elenco rispezzato in argomenti, le
opzioni MCP dopo il prompt, il prompt passato anche alle sessioni riprese, un
livello di autonomia sconosciuto che da' le mani libere.

Il giro delle mutazioni intanto e' diventato un modulo: era la seconda volta
che lo scrivevo (D62). Ora `_mutazioni.py` fa il giro e i due file accanto
dichiarano solo i punti da rompere.


## 6 settembre 2026, mattina — Due elenchi di guardie che sapevano cose diverse

Aperto CANT-7 dalla parte che si puo' aprire — la configurazione — e la prima
domanda del metodo (*cosa c'e' gia'?*, D99) ha risposto male.

`nova-core/src/config.rs` dichiarava a mano i tre livelli di autonomia, i
percorsi protetti e i comandi vietati. Cioe' esisteva un secondo elenco di
guardie, accanto a quello di `nova/config.py`. E come tutti gli elenchi
separati sapeva cose diverse:

- al demone mancavano **`cipher /w`** e **`wevtutil cl`**. Il primo cancella
  lo spazio libero, cioe' rende irrecuperabile cio' che era gia' stato
  cancellato; il secondo svuota i registri eventi di Windows. Sono due
  comandi che stanno nella stessa pagina del manuale di chi vuole non
  lasciare traccia, ed erano tutti e due nell'elenco di NOVA;
- a NOVA mancavano le due forme Unix, `mkfs` e `rm -rf /`, che c'erano solo
  dal lato Rust;
- e al demone mancava `C:\ProgramData\Microsoft` fra i percorsi protetti.

Nessuna delle tre era una scelta. Erano tre conseguenze della stessa cosa.

**Ma il guaio peggiore non era l'elenco, era il meccanismo.** Il demone
confrontava per **sottostringa**. Per non bloccare `Get-Date -Format o` con
la voce `format `, si era dovuto aggiungere una regola sua: «il pattern conta
solo se sta dove starebbe un comando». Ingegnosa, e non esisteva dall'altra
parte — dove i motivi sono espressioni regolari e `\bformat\s+[a-z]:` non ha
mai avuto quel problema. Due meccanismi sullo stesso elenco vuol dire che la
stessa domanda ha due risposte: `vssadmin.exe delete shadows /all` — col
punto exe, che e' come si scrive quando si copia da un forum — passava dal
demone e veniva fermato da NOVA.

Ora l'elenco e' uno: sta in Python, perche' e' li' che l'utente lo puo'
cambiare, e `_estrai_guardie.py` lo porta in `nova-strumenti::predefiniti`,
accanto al meccanismo che lo applica. Il demone non ha piu' un suo confronto:
usa `Guardie`, che un banco confronta gia' col Python.

Una cosa in piu', e non e' una sfumatura: i predefiniti ora si **aggiungono**
a quelli della configurazione invece di lasciarsi sostituire. Il modulo delle
guardie del demone dice di se' che tiene i divieti non negoziabili; un
`core.json` salvato prima che l'elenco crescesse non e' una scelta
dell'utente, e' un elenco che si e' congelato — ed e' esattamente cio' che era
successo col prompt di sistema, dove una copia vecchia su disco aveva tolto a
NOVA per mesi una capacita' che aveva. Aggiungerne si puo'; toglierne uno di
quelli si fa cambiando NOVA, non dimenticando di aggiornare un file.

**La prova che conta non e' quella sui pattern.** Quella dice che oggi le due
liste coincidono, e domani non dice piu' niente. Quella che tiene ferma la
riparazione va a cercare **se ne esiste un secondo**: guarda tutti i
centoquarantasette file Rust e si arrabbia se `vssadmin`, `bcdedit`,
`wevtutil`, `cipher /w` o `rm -rf` compaiono dentro del codice invece che
dentro un commento (D135, D185).

E l'ho scritta sbagliata al primo giro. Cercavo le stringhe con
un'espressione regolare che accoppia le virgolette, e non funziona: basta una
virgoletta dentro un commento e da li' in poi le coppie sono tutte spostate
di uno. Aggiungendo apposta un `"vssadmin delete shadows"` dentro un file per
vedere se la prova diventava rossa, e' rimasta verde. Riga per riga, saltando
i commenti, funziona — e adesso lo so perche' l'ho visto diventare rosso.

Una coda alla giornata, piccola e gia' vista. Facendo girare la suite Python
**insieme** al `cargo test` di tutto lo spazio di lavoro, `test_cerca.py` e'
diventata rossa; da sola passa in tre secondi. Avvia un Chrome vero e aspetta
due volte la rete, e con la macchina occupata i novanta secondi predefiniti
non le bastavano. Non l'ho archiviata come «capita»: ha adesso il suo tempo
dichiarato, `# banco: attesa 240`, come il promemoria (D156). Un rosso che
dipende da cosa gira accanto non dice niente sul codice, e uno che si vede una
volta su tre e' peggio di uno che si vede sempre.


## 6 settembre 2026, pomeriggio — Ventuno elenchi, e nove che nessuno guardava

Trovate le due liste di guardie che sapevano cose diverse, la domanda giusta
non era «l'ho riparata?». Era: **quanti altri elenchi sono in quello stato?**

Contati: ventuno `pub const NOME: [&str; N]` nei crate. Otto sono generati da
un estrattore, quindi identici per costruzione. Degli altri tredici, **nove
non avevano nessuno che li confrontasse col Python**: le variabili d'ambiente
delle cartelle sincronizzate, le estensioni delle immagini, i segnaposto del
prompt, i segni di limite d'uso, le parole pesanti dell'MCP, i sei modi in
cui llama.cpp dice «non ci sta in memoria», i tipi generici e i prefissi del
vault, gli strumenti trasparenti alla ripetizione.

Buona notizia: coincidevano tutti e nove. Cattiva: coincidevano **per
fortuna**. Nessuno di quei nove sarebbe diventato rosso se una delle due
parti fosse cambiata da sola — che e' esattamente cio' che era successo alle
guardie.

Adesso c'e' `test_elenchi_gemelli.py`, e la cosa che fa non e' il confronto di
oggi. E' che li **conta tutti**, e pretende che ognuno sia in uno di tre
stati: generato, gemellato, o dichiarato senza gemello con scritto perche'.
Un elenco nuovo che non e' in nessuno dei tre fa diventare la prova rossa
(D186). Non serve che io mi ricordi: serve che non si possa dimenticare.

Scrivendola sono venute fuori due cose.

La prima: le forme non coincidono quasi mai. Le estensioni in Python hanno il
punto davanti e in Rust no; i tipi generici di qua sono un insieme e di la'
una lista, quindi l'ordine non c'e'; i segni di memoria finita in Python non
sono un elenco affatto — sono un'alternanza dentro un'espressione regolare, e
senza distinzione fra maiuscole e minuscole. Ognuna di queste differenze
adesso e' **scritta accanto al confronto**, che e' il posto dove serve.

La seconda: due «lo confronta un altro banco» erano false. `NON_SI_VERSANO`
non lo nominava nessuno, e `GIORNI` era confrontato — ma con una copia
**ricopiata dentro la prova stessa**. Confrontare Rust con una lista che ho
riscritto io nel test non prova niente: prova che ho ricopiato due volte allo
stesso modo (D112). Il gemello vero era `giorni` dentro `get_datetime`, una
variabile locale — cioe' il posto dove un elenco si nasconde meglio, perche'
non lo trovi cercando le maiuscole.

Guastata apposta una voce dell'elenco dell'MCP: rosso, e dice quale voce
manca da che parte. E aggiunto un elenco finto in un crate: rosso, e dice
dove metterlo.


## 6 settembre 2026, mezzogiorno — Due decisioni che non erano mie

Due cose di stamattina le ho lasciate a Gio, e ha risposto tutte e due.

**Il demone girava col binario vecchio.** `novad.exe` sul disco era del 5
settembre e il processo era partito stamattina da quello: la riparazione
delle guardie esisteva nel sorgente e non nel programma acceso. Non me n'ero
accorto scrivendola — me ne sono accorto perche' `cargo build` ha fallito
dicendo che non poteva sostituire il file, ed era in uso. Un errore di
compilazione che dice una cosa vera sul mondo.

Fermarlo e riavviarlo e' un'azione sul PC di qualcun altro mentre lo sta
usando, quindi ho chiesto. Fermato, ricompilato, riavviato: quarantanove
capacita', come prima, e adesso col fix dentro.

**E il `config.json`.** Lato demone avevo gia' deciso che i predefiniti delle
guardie si aggiungono invece di lasciarsi sostituire — li' e' facile, quel
modulo dice di se' che tiene i divieti non negoziabili. Lato NOVA no: quella
e' la configurazione dell'utente, e la regola che Gio mi ha dato e' che
l'utente resta responsabile di cio' che chiede. Cosi' ho chiesto invece di
decidere.

Risposta: si uniscono, ma **solo per le guardie**. Fatto cosi': tutto il
resto della configurazione continua a funzionare come prima — il salvato
vince — e `forbidden_command_patterns` e `protected_paths` diventano
«predefiniti piu' i tuoi». Aggiungerne si puo'; togliere uno di quelli di
fabbrica si fa cambiando NOVA.

Con una condizione che mi sono messo da solo: **NOVA lo scrive**. In
`avvio.log` finisce una riga che dice quali guardie ha rimesso e in che
campo. Aggiungere qualcosa alla configurazione di qualcuno senza dirglielo
sarebbe l'altro modo di sbagliare, e sarebbe pure peggio — perche' avrei
appena finito di scrivere che un elenco che cambia da solo e' il difetto.


## 6 settembre 2026, pomeriggio — Le procedure che si dividono il contatore

Cercato cosa resta di portabile con l'inventario invece che a impressione, e
saltata fuori `ricette.unisci`: cinquantatre' righe, aritmetica pura, e il
crate e il banco esistono gia'. Il posto giusto da cui continuare.

Cosa fa, e perche' esiste: ventotto procedure archiviate e solo quattro usate
piu' di una volta, perche' «Controllo posta Gmail» e «Controllo ultime email
Gmail» sono la stessa cosa e si dividono il contatore. Divise, nessuna delle
due arriva alle tre volte che fanno scattare il suggerimento
dell'automazione. Il gradino successivo non si presenta mai, e guardando NOVA
non c'e' niente che dica perche' (D187).

Due cose che sembrano dettagli e non lo sono.

La soglia di fusione e' 0,75 contro lo 0,30 con cui si sceglie cosa mostrare.
Non e' una taratura piu' fine: e' il **verso opposto**. Proporre una
candidata di troppo costa qualche centinaio di token; fondere due cose
diverse perde una procedura per sempre.

E l'archivio torna nell'ordine in cui stava. Sembra pulizia, e invece:
`unisci` gira a ogni registrazione, e quando si supera il tetto delle
sessanta si taglia **in coda**. Un elenco che si rimescola da solo cambia in
silenzio anche chi viene buttato.

**Otto mutazioni, e due sono passate.** Non per un difetto del codice: per un
difetto dei miei scenari, che erano tutti gia' ordinati per «quante volte e'
servita». Invertire l'ordine di assorbimento non cambiava niente di
osservabile, e togliere il riordino finale nemmeno — perche' l'ordine finale
era gia' quello.

Aggiunti tre scenari che quel difetto lo mostrano: tre procedure distinte in
un ordine che non e' quello di assorbimento; due gemelle con un'estranea **in
mezzo**, cosi' che il posto della fusa si veda; e una catena — A somiglia a
B, B somiglia a C, A e C no — dove chi assorbe per primo cambia **quante**
ne restano, non solo come si chiamano. Con quelli, otto su otto: sette rosse
e una dichiarata equivalente.

Ho anche chiuso un buco che nessuna mutazione avrebbe trovato: le tre soglie
di `ricette` non si vedevano da nessuno scenario, perche' il banco le passa
da fuori. Una che fosse cambiata da una parte sola sarebbe rimasta verde per
sempre. Ora il banco le dichiara e il Python le confronta.


## 6 settembre 2026, pomeriggio — La mappa dei dati taceva su sei posti

Continuando l'inventario del portabile sono arrivato a `dati.py`, che risponde
a «dove stanno le mie cose». Prima di portarla ho fatto la domanda che
funziona da stamattina: non «e' scritta bene?» ma **«e' completa?»**.

No. E in due modi opposti insieme.

Prometteva `pianificate.json`, e nessuno scriveva un file con quel nome — il
vero e' `pianificazione.json`. Siccome l'elenco mostra solo cio' che esiste,
quella voce **spariva**: chi chiedeva dove stanno i suoi dati non sentiva
parlare delle cose che NOVA fa da sola. Non un errore: un silenzio.

E taceva su sei posti veri. Due sono i piu' delicati di tutti dopo le
credenziali:

- **il profilo del browser** che NOVA guida. Dentro ci sono i cookie e le
  sessioni aperte dei siti su cui lavora per te. Chiunque copi quella
  cartella entra dove sei entrato tu, e nella mappa dei dati non c'era;
- **la cartella delle schermate**, che sono fotografie di cio' che avevi
  sullo schermo. E sta perfino in un posto diverso dagli altri — sotto casa,
  non sotto `%APPDATA%` — quindi non la trovavi nemmeno per caso.

Gli altri quattro: gli avvisi gia' dati, i log di avvio, il filo della
conversazione con Claude Code, e il diario delle procedure.

**La riparazione vera non e' stata aggiungere le voci.** E' stata smettere di
ricalcolare i percorsi dentro la mappa: adesso ogni voce la dice il modulo
che quel file lo scrive (D188). Un percorso scritto due volte e' un percorso
che prima o poi diverge — ed erano gia' divergenti in tre punti, invisibili
perche' su Windows coincidono per caso e NOVA gira su Windows. Le due che
restano scritte a mano sono dichiarate col perche': `segreti.dat` lo scrive
il demone in Rust, `procedure.log` non passa da nessuna funzione.

E la prova non guarda l'elenco: legge il **codice**. Cerca ogni espressione
che finisce con «NOVA» e ci attacca un nome — che e' come ogni modulo si
costruisce il proprio percorso, ognuno con un nome di variabile diverso — e
pretende che la mappa lo copra, o che qualcuno abbia scritto perche' no.
Provata togliendo una voce e rimettendo un percorso a mano: rossa tutte e
due le volte, e dice quale.

E' la terza volta oggi che la stessa domanda paga: *questo elenco, chi lo
confronta con la realta'?* Le guardie, gli elenchi dichiarati in Rust, e
adesso la mappa dei dati. Tre volte su tre la risposta era «nessuno», e tre
volte su tre c'era gia' qualcosa di sbagliato dentro.

Quarta volta, stessa domanda, stesso mestiere: **i nomi degli strumenti**.
NOVA li scrive in tre posti — l'elenco dei permessi passato a Claude Code, le
regole operative, il suggerimento sulla memoria — e in nessuno dei tre c'era
qualcuno che li confrontasse con gli strumenti che esistono davvero.

Stavolta erano tutti giusti: trentatre' permessi, undici nomi nel prompt,
zero fantasmi. Ma e' proprio il caso in cui la prova serve di piu', perche'
il difetto qui **non da' errore**: da' una capacita' che manca e nessuno sa
perche'. E' costata due volte gia' — `Read` fuori dai permessi, e i nomi del
demone cercati col punto invece che col trattino basso.

La prova guarda tre direzioni, e la terza e' quella che non mi era venuta in
mente per prima: uno strumento **insegnato dal prompt ma fuori dai
permessi**. E' peggio degli altri due casi, perche' il modello ci prova, si
vede rifiutare, e non ha modo di capire che il problema non e' la sua
richiesta — quindi ci riprova, o si convince di non poter fare una cosa che
puo' fare (D189).

Una nota su cosa **non** si puo' controllare: i nativi di Claude Code —
`Read`, `Glob`, `Grep`, `WebSearch`, `WebFetch` — non sono nostri e non c'e'
nessun elenco da cui leggerli. Sono l'unico posto del progetto in cui dei
nomi di strumento sono ricopiati a mano, e la prova lo dichiara invece di
farlo di nascosto.

Una coda, e mi ha ripreso subito. Scrivendo quella prova avevo messo in un
commento che i nativi di Claude Code sono «l'unico posto del progetto in cui
un nome di strumento e' ricopiato a mano». Era **falso**: gli stessi nomi
stanno anche dentro `mcp_kb._rischio`, che classifica le richieste di
permesso che arrivano *da* Claude Code. Due elenchi separati, di nuovo, nella
prova che serviva a trovare i due elenchi separati.

Adesso si confrontano, e in tutte e due le direzioni. La seconda direzione ha
tolto subito due nomi che avevo messo a memoria — `Task` e `TodoWrite` —
che nessuno permette e nessuno classifica. Un elenco di riferimento che
cresce a intuizione smette di essere un riferimento.

E la mappa dei dati me ne aveva nascosta un'altra, sotto il naso. Chiedendo a
NOVA «dove stanno i miei dati» la risposta era **4,28 GB**; chiedendo la
stessa cosa al disinstallatore, **19,93**. La differenza e' il modello
scaricato: quindici gigabyte e mezzo, il file piu' grosso di tutti, che il
rendiconto in JSON elencava e il racconto per l'utente no.

Nessuno dei due era sbagliato. Erano due elenchi — la stessa cosa che avevo
appena finito di riparare, una funzione piu' in la' nello stesso file. Adesso
c'e' `tutto()`, e tutti e due passano di li'.

Vale la pena dirlo perche' e' la lezione della giornata nella sua forma piu'
pura: non l'ho trovata guardando il codice. L'ho trovata **facendo le due
domande e confrontando le due risposte** — che e' l'unica cosa che un elenco
scritto due volte non sopravvive.

Ultimo giro dello stesso mestiere, e stavolta era pulito: i trentatre'
strumenti che il server MCP di NOVA **dichiara** e i trentatre' che
**smista** sono gli stessi, in tutte e due le direzioni. Un nome dichiarato
senza gestore e' uno strumento che il programma dall'altra parte vede,
chiama, e si sente rispondere «sconosciuto»; un gestore senza dichiarazione
e' l'opposto — una cosa che NOVA sa fare e che nessuno le chiedera' mai,
perche' non l'ha detto.

Sei confronti in un giorno, quattro difetti veri. La domanda che li ha
trovati tutti e' sempre la stessa, e non ha niente a che vedere col leggere
il codice: **questo elenco, chi lo confronta con la realta'?**


## 6 settembre 2026, sera — Leggere la risposta e' una decisione

Tornato al porting con una scoperta che avevo fatto e non usato: `nova-voce`
usa gia' `ureq` per parlare con ElevenLabs. La libreria HTTP non e' una
scelta aperta, e' una scelta gia' fatta in casa (D99, ancora). Quindi il
pezzo dei cervelli che parla in rete si puo' fare senza chiedere niente a
nessuno.

Ma prima della rete viene una cosa che rete non e': **leggere cio' che il
fornitore ha risposto**. Sembra parsing e non lo e', perche' sbagliarlo non
da' un errore — da' una risposta **vuota**. E per chi guarda NOVA una
risposta vuota e' indistinguibile da un modello che non ha saputo rispondere:
il difetto non si scopre, si attribuisce al modello (D190).

I punti dove si sbaglia sono tutti minuscoli:

- la lista delle scelte puo' essere **vuota**, e «la prima di zero» in Python
  non e' un errore: c'e' un `or [{}]` messo li' apposta;
- il ragionamento arriva con **due nomi**, `reasoning_content` e `reasoning`,
  perche' i fornitori non si sono messi d'accordo. Vince il primo — ma solo
  se non e' la stringa vuota, perche' in Python `"" or x` da' `x`. Senza quel
  dettaglio, un fornitore che manda il campo vuoto fa sparire il ragionamento
  invece di far prendere l'altro nome;
- oppure sta **dentro** il testo, in un `<think>` che a volte non e' chiuso
  perche' il modello si e' interrotto;
- e i token contati arrivano come stringa, o con la virgola.

Su quest'ultimo ho lasciato una differenza **voluta**, e l'ho scritta in una
prova invece di nasconderla: `int("abc")` in Python solleva, e il turno
intero va perso; qui vale zero. Un fornitore che sbaglia a contare i token
non deve poter buttare via una risposta che il modello ha gia' dato.

Diciotto corpi di risposta confrontati col `chat` vero — chiamato con la rete
sostituita, cosi' quello che si misura e' il codice che gira. Cinque
mutazioni nuove, cinque rosse; diciassette su diciassette in tutto il banco
dei cervelli.

I casi che contano non li ho trovati pensando: li ho trovati chiedendomi
**cosa vedrei di diverso** se ognuno di quei dettagli fosse sbagliato. Due
scenari sono nati cosi' — quello coi due nomi del ragionamento insieme, e
quello col primo vuoto — e senza di loro due mutazioni sarebbero passate.


## 6 settembre 2026, sera — Il giro dei tentativi, e il banco che ha preso me

Con le decisioni portate, il pezzo che parla in rete e' diventato piccolo. Ma
non e' *tutto* rete: dentro c'e' la politica, e la politica e' fatta di
distinzioni che se si perdono costano.

La rete l'ho messa **dietro un tratto**. Non per eleganza: un giro di
tentativi che si puo' provare solo con un server acceso e' un giro che
nessuno prova. Cosi' invece il copione delle risposte lo scrive la prova —
due silenzi e poi una risposta buona, una quota finita col tempo dichiarato,
un 400, un corpo che non e' JSON — e non serve accendere niente (D191).

Le distinzioni che ci vivono dentro sono tre:

- **quota finita non e' un errore del compito.** Detto cosi', il router mette
  in pausa quel gradino e ripiega su un altro fornitore. Detto come errore
  qualunque, il ripiego non parte mai e all'utente arriva sotto gli occhi il
  JSON del fornitore;
- **una richiesta sbagliata non si riprova.** Un 400 rimandato uguale tre
  volte resta un 400;
- **il silenzio si racconta in due modi**, perche' le cure sono due: un
  server in casa che non risponde di solito e' spento e si riaccende; uno su
  internet o e' giu' lui o non c'e' rete.

**E poi il banco ha preso me.** Scrivendo il Rust avevo tolto l'attesa dopo
l'ultimo tentativo — «tempo regalato a nessuno», ci avevo pure messo il
commento. Ragionevole, e sbagliato: il porting non e' un'occasione per
migliorare, ed e' scritto in cima al primo crate che ho portato. Il confronto
col Python e' diventato rosso su due giri, e la differenza era nelle attese:
`[2, 5]` di qua, `[2, 5, 8]` di la'.

Quegli otto secondi pero' esistono davvero. Col modello locale spento, NOVA
aspettava 2+5+8 = quindici secondi di sonno prima di dire «non risponde,
riaccendilo» — una frase che era gia' decisa al primo tentativo. Quindi non
l'ho rimessa: l'ho **tolta anche dal Python**, e adesso le due parti dicono
la stessa cosa e la dicono otto secondi prima.

E' la seconda volta oggi che il confronto trova qualcosa che nessuno stava
cercando. La prima era un difetto del Python; questa era mio.

E poi la rete vera, che e' la parte corta: venticinque righe dietro lo stesso
tratto del copione. `ureq`, e non un'altra libreria, per la ragione piu'
noiosa e piu' buona — **c'e' gia'**, `nova-voce` ci parla con ElevenLabs, e
portarsi dietro un secondo cliente HTTP per la stessa cosa vuol dire due
comportamenti da conoscere invece di uno.

Provata con un server vero: un `TcpListener` su una porta a caso che risponde
una volta sola e poi chiude. Tre prove — una risposta buona, un 429 col suo
`Retry-After`, e una porta chiusa. La lunghezza del corpo la conta il server,
non io: scriverla a mano e' un numero da tenere aggiornato, cioe' una prova
che un giorno fallisce per il motivo sbagliato.

Ed e' fallita **una volta**, girando insieme alle altre e non da sola: sette
secondi di attese vere in mezzo, e cinque secondi di timeout non bastavano
piu'. Non l'ho archiviata come «capita» — e' la forma peggiore di prova, e la
conosco. Ora il tratto si prova senza passare dal giro dei tentativi, e i
timeout delle prove sono trenta secondi: non servono a niente quando funziona,
servono a non diventare rossi quando la macchina e' occupata (D156). Due giri
interi dello spazio di lavoro dopo la modifica: mille e due prove, zero rosse.

Ultima cosa della giornata, e non l'avevo cercata. Girando la suite,
`test_appunti.py` e' diventata rossa; da sola passava. La tentazione era
archiviarla come «capita» — l'avevo gia' fatto stamattina con `test_cerca`,
dove era vero.

Stavolta no. Gli appunti di Windows **sono del sistema, non nostri**:
chiunque stia copiando qualcosa in quell'istante li tiene in mano per qualche
millesimo di secondo, e `OpenClipboard` in quel millesimo fallisce. NOVA
provava una volta sola. Quindi ogni tanto risponde «gli appunti sono
occupati» per un'operazione che sarebbe riuscita dieci millisecondi dopo, e
chi guarda vede un difetto di NOVA invece di una coda (D192).

Non era la prova a essere fragile: era NOVA. Dieci tentativi a dieci
millesimi — un decimo di secondo che nessuno percepisce — e la politica messa
**fuori** dal codice che tocca Windows, perche' e' l'unica parte che si puo'
provare senza avere degli appunti occupati davvero.

Il binario in `bin/` era del 5 settembre, quindi la riparazione non sarebbe
arrivata a niente: ricostruito e rimesso li'. Quattro giri di fila della
prova, quattro verdi.

E una nota per Gio, che non e' un difetto: `bin/SHA256SUMS.txt` non e'
tracciato da git, elenca **tre** binari su quindici, e tutti e tre hanno un
hash che non e' piu' quello dei file. Il manifesto vero lo genera la CI al
momento del rilascio (`dist/SHA256SUMS.txt`), quindi quello in `bin/` e' un
avanzo locale: o si rigenera sapendo cosa contiene, o si butta.


## 6 settembre 2026, sera — Cosa vede chi non e' Gio

A ruota libera, e allora ho preso la prima delle cinque frasi del cancello
della beta: *«qualcuno che non e' l'autore l'ha installato, su una macchina
che non e' quella»*. Non posso installarlo altrove. Posso pero' fare l'unica
cosa che di qui si puo' fare: **leggere cosa NOVA dice a chi non ha gia'
tutto**.

Prima sorpresa, buona: i percorsi personali non sono un problema. `nova/` e
`core/crates/` non contengono la cartella personale di chi scrive, e c'e' gia'
una prova che tiene pulito il README. Anche i percorsi ostili — spazi,
accenti, apostrofi — hanno il loro banco. Chi ci ha pensato prima di me ha
fatto un buon lavoro, e la domanda «cosa c'e' gia'?» me l'ha risparmiata
tutta (D99).

Seconda sorpresa, meno buona. C'e' una regola di casa sui messaggi, e non e'
scritta da nessuna parte: *dire cosa manca e cosa fare*. «manca sounddevice:
si installa con pip install sounddevice». «Claude Code non trovato.
Installalo con: npm install -g …». «Non trovo l'orb: se hai installato con
install.ps1 dovrebbe stare in bin\». Sono decine, e sono tutte cosi'.

Tranne tre. E sono, precisamente:

- **«non trovo ne' Edge ne' Chrome»**;
- **«Binario llama-server non trovato: C:\…»**;
- **«Modello GGUF non trovato: C:\…»**.

Cioe' i tre che vede **solo chi non ha gia' tutto**. Su questa macchina non
li legge nessuno, e infatti nessuno li aveva mai letti. Sono i primi tre che
incontra chi installa NOVA adesso.

Riscritti (D193). E la cosa che ho imparato scrivendoli: la cura non e' solo
un comando. In tutti e tre i casi la meta' che serve davvero e' **cosa
continua a funzionare** — senza browser la ricerca sul web c'e' lo stesso,
senza modello locale ci sono claude e le API. Chi ha appena installato
qualcosa e legge «non trovo X» pensa che sia rotta; sapere che non lo e' vale
quanto sapere dove si scarica X.

Poi ho messo la regola in una prova, e la prova ha continuato a lavorare
dopo di me. Ha trovato altre tre cose:

- un GGUF interrotto diceva **quanti MB mancano** e non che va riscaricato —
  e un file a meta' sembra a posto guardando la cartella;
- «manca la chiave ElevenLabs» non diceva dove si mette una chiave;
- e quella frase era scritta **due volte**, in `stt` e in `tts`. Ne ho
  riparata una, e la prova mi ha fatto vedere l'altra rimasta cruda. Adesso
  e' una sola (D73).

**Due volte, scrivendo la prova, ho sbagliato lo strumento invece del
soggetto** — e la seconda mi ha insegnato qualcosa. La prima: leggevo solo i
messaggi *sollevati*, e i piu' gentili non si sollevano affatto («senza
PyQt6-WebEngine resta il sorgente» e' scritto, non lanciato). La seconda, piu'
insidiosa: un `f"manca X: " "installa con pip install X"` per l'albero
sintattico sono **due pezzi**. Il primo dice che manca qualcosa e non dice
cosa fare; il secondo dice cosa fare e non sembra un'assenza. Letti separati,
un messaggio perfetto risulta rotto e uno rotto passa — e li ho visti fare
tutte e due le cose nello stesso giro.

Due code, e sono tutte e due il banco che lavora.

La prima: cambiando il messaggio del GGUF interrotto ho rotto
`test_modelli_rust.py`, perche' quella frase ha un gemello in Rust e ne
avevo riscritta una sola. E' la terza volta oggi che il confronto prende
**me** invece del codice, ed e' esattamente il lavoro per cui esiste.

La seconda: `test_cerca.py` e' andata rossa due volte in una giornata,
sempre insieme alle altre e mai da sola, e stamattina le avevo dato un tempo
piu' lungo credendo fosse il carico. Non era quello. Un motore di ricerca e'
**di qualcun altro**: puo' strozzare chi chiede troppo in fretta, puo'
rispondere una pagina anti-bot, puo' essere giu'. La prova dava la colpa a
NOVA per una cosa che NOVA non controlla — cioe' faceva l'errore che il banco
ha smesso di fare quando ha imparato «non provabile» (D164), un livello piu'
in la'.

Adesso riprova una volta e poi si **dichiara**: se il motore non ha dato
risultati lo scrive e esce 2. Quel che resta rosso e' cio' che deve restarlo,
perche' fallisce in un altro modo: NOVA che non sa guidare il browser, o il
codice che si rompe.

E' la stessa lezione della cosa degli appunti, girata al contrario. Li' un
rosso intermittente era un difetto vero e stavo per zittirlo; qui era davvero
il mondo fuori, e allargare il budget non bastava — serviva dirlo. La regola
buona non e' ne' «allarga» ne' «ripara»: e' **chiedere di chi e' la cosa che
non ha funzionato**.

E una terza coda, che e' la piu' istruttiva delle tre perche' il difetto
l'avevo scritto io un'ora prima.

Il banco dei cervelli e' diventato rosso girando insieme a tutto lo spazio di
lavoro, sempre sulla stessa prova — quella che accende un server vero su una
porta a caso — e mai da solo. Stamattina avrei allargato il timeout. Stavolta
sono andato a vedere, e la causa e' bella: **una prova si prendeva il server
di un'altra**.

Il server rispondeva una volta sola e poi chiudeva. Accanto c'era la prova
che verifica cosa succede su una porta chiusa, e per averne una prendeva una
porta libera e la lasciava andare subito. Fra il lasciarla andare e il
provarci, il sistema poteva assegnare quella stessa porta al server di
un'altra prova — che a quel punto si vedeva arrivare la connessione
sbagliata, la serviva, e moriva. Chi lo stava usando davvero trovava la porta
chiusa.

Due riparazioni, e nessuna delle due e' un timeout: il server adesso serve
**in cerchio** invece di una volta sola, e la prova sulla porta chiusa usa la
porta **uno**, dove non ascolta mai nessuno. Cinque giri di fila del crate,
cinque verdi.

Tre rossi intermittenti in una giornata, tre cause diverse: uno era davvero
il carico, uno era un difetto di NOVA, e uno era una prova che rubava a
un'altra. Se li avessi trattati tutti e tre allo stesso modo — allargando il
budget — avrei nascosto due cose vere su tre.

## 7 settembre 2026 — La regola che credevo stesse in un posto solo

`avvio.log` era a 2,8 MB. Non e' un problema di spazio — sono megabyte, non
gigabyte — ma quel file esiste apposta per essere aperto il giorno che
qualcosa non parte, e a 13.186 righe non lo apre piu' nessuno. Sono andato a
vedere cosa c'era dentro prima di decidere cosa fare, ed e' stata la mossa
buona: 8.812 righe distinte su 13.186, e una riga che si ripeteva
**diciassette volte dentro lo stesso processo**. Due difetti, non uno, e
nessuno dei due si cura con l'altro — accorpare non mette un tetto, il tetto
non toglie il rumore.

La regola per il tetto esisteva gia': il registro del vault potava a due
megabyte e teneva il precedente. L'ho spostata in `nova/rotazione.py`
convinto di prendere l'unica copia esistente e di darla agli altri dodici
posti che non la conoscevano — che e' D72, una lezione imparata in un posto
non si sposta da sola.

Poi ho scritto la prova che obbliga gli altri a passarci, e la prova mi ha
risposto che i posti erano **quattro**. Il registro delle azioni ne aveva una
sua, con 2.000.000 di byte invece di 2.097.152: due megabyte da
fruttivendolo, novantasettemila byte di differenza che non avrebbe mai
notato nessuno. I guasti ne avevano una terza, mezzo megabyte, che teneva le
ultime duecento righe e **buttava via il resto** — quello era anche l'unico
difetto vero fra i quattro: chi cercava un guasto di ieri non lo trovava
piu'. E `kb_setup` una quarta. In piu' il file vecchio si chiamava in **tre**
modi diversi — `.jsonl.1`, `.1.jsonl`, `.1.log` — e su quale fosse quello
giusto ho scelto male: avevo messo il numero in fondo per abitudine, e la
prova del vault e' diventata rossa. Ha ragione lei. Con l'estensione in
fondo, `guasti.1.jsonl` si apre ancora con cio' che apre `guasti.jsonl`; su
Windows l'estensione **e'** il programma, e un file storico su cui clicchi
due volte per niente e' un file che non guardi.

Nessuna delle quattro era sbagliata da sola. Erano sbagliate insieme, perche'
erano quattro risposte alla stessa domanda (D73). E il punto che mi resta e'
un altro: **stavo aggiungendo la quinta**, e senza la prova avrei scritto nel
diario che la regola adesso sta in un posto solo. Sarebbe stata una frase,
non un fatto.

Le mutazioni hanno preso anche me. Due sono sopravvissute al primo giro, e in
tutti e due i casi aveva ragione il mutante: provavo che si pota **prima** di
scrivere su un file da centosessanta byte, dove nessuno dei due ordini pota
niente, e provavo che l'accorpamento e' per file usando due righe diverse su
due file diversi — dove anche una memoria unica per tutti darebbe la stessa
risposta. Terza volta in questo cantiere che uno scenario troppo ordinato fa
sembrare provata una cosa che non lo e'. E la quarta e' arrivata subito
dopo, su una prova che avevo scritto io dieci minuti prima: controllavo che
la riga vecchia si legga ancora **e** che l'ordine sia giusto, ma l'ordine lo
controllavo chiedendo «compare dopo il primo posto?», che e' vero anche
leggendo i due file al contrario. Quel che distingue i due ordini e' chi sta
**in fondo**.

Il difetto vero, pero', e' saltato fuori alla fine e non c'entra col tetto.
Il registro delle azioni si potava gia', da sempre, e `leggi` guardava solo
il file vivo. `cerca` esiste per «cosa ho mandato a quella societa'?» tre
settimane dopo: il giorno della potatura quella domanda avrebbe cominciato a
rispondere «niente». Nessun errore, nessuna riga di log, nessun modo di
capire perche' — e il README promette proprio quella cosa, «cio' che non si
annulla, si annota **e si ricerca**». Adesso legge anche lo storico, e prima
di quello vivo, perche' l'ordine e' il tempo.

Non l'ho trovato leggendo il codice. L'ho trovato perche' unificare la regola
mi ha costretto a chiedermi, per ogni file potato, **chi lo rilegge**.

## 9 settembre 2026 — Il campo che diceva la verita' ed era inutile

Gio: «di fatto non posso fare "apri" cercando il percorso». Il campo del
modello locale dice «qui si punta a un file che hai gia'» sopra una casella
di testo vuota, e ha ragione: chi non ricorda dove sta il suo GGUF non ha
nessun posto dove guardare.

La prima idea era il bottone Sfoglia con la finestra di Windows, che vuole
una dipendenza nuova nel guscio. Poi ho fatto la domanda che si e' gia'
pagata sei volte in questo cantiere — **cosa c'e' gia'?** — e la risposta era
tutta li': `nova/modelli_trova.py` sa cercare i GGUF nei posti dove
finiscono davvero, ordinarli dal piu' adatto, dire quanti GB pesano e se
hanno accanto il proiettore. E `verifica_file` sa distinguere «non esiste»
da «non e' un GGUF» da «e' un GGUF ma non e' finito di scaricare» — che e' il
caso cattivo, perche' il file c'e' e guardando la cartella sembra a posto.

Lo chiamavano solo l'installer e la riga di comando. Sulla macchina di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X)
quel modulo trova sei modelli in venti secondi, con le dimensioni giuste. La
capacita' c'era, e chi ne aveva bisogno non la vedeva: la stessa forma di
D188 e D193, e si trova solo guardando cosa NOVA mostra a chi non l'ha
appena installata. Zero dipendenze nuove, un modulo di guscio che apre la
porta e non ripete nessuna regola.

### Il controllo che accusava il falso

Non potevo provarlo cliccando: Gio stava usando il PC. Allora l'ho provato
dall'altra parte, e chiedendomi come si controlla un `invoke('nome')` — che
e' una stringa, e se il nome e' sbagliato **non succede niente**. Nessun
errore, nessuna riga di log: un bottone che si preme e non fa niente, il
difetto piu' difficile da attribuire, perche' sembra rotto il programma e non
il collegamento. Nessuna prova lo guardava.

La prima versione del cercatore chiedeva `invoke(` e le pagine scrivono
`invoke?.(`. Risultato: cinque comandi vivissimi dichiarati morti. Se avessi
creduto al mio stesso controllo avrei tolto meta' della chat.

Da li' la parte che tengo. Non basta che un cercatore trovi: bisogna sapere
**se ha perso qualcosa**, e per saperlo non ci si puo' affidare al cercatore
stesso. Adesso conta tutte le volte che compare la parola e pretende di
averle riconosciute tutte, cosi' una forma nuova diventa rossa invece di
sparire. Un controllo che accusa il falso e' un controllo che si smette di
leggere, ed e' peggio di nessun controllo — perche' il giorno che ha ragione
nessuno gli crede.

Uscita di lato: `stato_orb` non lo chiama davvero nessuno, e il commento nel
codice dice perche' — «la chiamera' il demone quando NOVA pensa, ascolta o
parla». Finche' resta cosi' l'orb non cambia mai aspetto. Non l'ho toccato,
ma adesso e' scritto in un posto dove si vede.

### «Ti devo ricordare che dobbiamo usare rust?»

Sei parole di Gio, e avevo appena fatto due volte lo stesso errore.

Serviva che il pannello dicesse quali GGUF ci sono. Ho fatto la domanda che
in questo cantiere si e' gia' pagata sei volte — cosa c'e' gia'? — ho trovato
`nova/modelli_trova.py`, ed ero perfino contento: nessuna dipendenza nuova,
niente logica riscritta. Poi serviva dire se Claude Code e' installato e
collegato, e ho scritto un modulo Python nuovo per esporre i `disponibile()`
che ogni cervello ha gia'.

`nova-modelli::trova` e `verifica_file` esistevano gia' in Rust, portate e
gemellate con un banco. `nova-cervelli::claude::perche_non_pronto` pure. Il
cantiere di questi mesi e' portare il Python in Rust, e io stavo aggiungendo
Python e facendo lanciare l'interprete al guscio per cose che aveva in casa.

L'errore non e' «non conoscevo quei crate». E' che **ho smesso di cercare
appena ho trovato una risposta**: una risposta che funziona chiude la domanda
con la stessa forza di una risposta giusta, e da dentro non si distinguono.
La regola che me ne resta e' piu' stretta di D99 — non «esiste gia' qualcosa
che fa questo?», ma «esiste gia' qualcosa che fa questo **dalla parte in cui
sto lavorando**?». Stavo scrivendo Rust: la prima cartella da aprire era
`core/crates`, non `nova/`.

La coda dice quanto era vera la svista. Portare quel pezzo sul serio ha
voluto dire scrivere `accesso.rs`, e cioe' scoprire che due funzioni **non
erano ancora portate**: trovare Claude nel PATH, e leggere che tipo di
abbonamento e'. Il lavoro c'era, e il mio giro dal Python me lo stava
facendo saltare invece che trovare.

La seconda ha tre trappole, tutte silenziose. `x or ""` di Python e' falso
anche per `0` e per `false`, quindi un `subscriptionType` a zero e'
«sconosciuto» e non «abbonamento 0». `.strip()` toglie anche i separatori di
unita' che `char::is_whitespace` non considera bianchi. E `.replace()` toglie
il prefisso **ovunque**, non solo in testa: quest'ultima l'ha trovata una
mutazione che restava verde, perche' il caso che avevo scritto aveva il
prefisso ripetuto all'inizio — dove `trim_start_matches` di Rust fa la stessa
identica cosa. Sedici casi di lettura delle credenziali, e sono i tre stupidi
quelli che avrebbero fatto dire a NOVA una frase falsa con sicurezza.

Nel frattempo Gio provava il pannello e mi ha detto la cosa piu' utile della
giornata: «non dice il modello attivo». Vero, e non ci avevo pensato perche'
guardavo l'elenco. Il modello in uso si sa **subito**, dalla configurazione,
senza aspettare nessuna ricerca — e se il file scelto sta in una cartella che
la ricerca non guarda, senza quella riga non lo avrebbe saputo mai.

## 10 settembre 2026 — Due ore di silenzio, e un campo che non esisteva

Gio: «Rimane cosi' anche quando son certo abbia scelto un modello. Comunque
intanto Nova e' rimasto bloccato in loop».

Due frasi, tre difetti, e sono legati.

**Il loop.** Alle 20:23 Gio scrive «spegniti». Alle 22:17 quel processo era
ancora vivo: due ore, 410 secondi di CPU, e **nessuna riga scritta da nessuna
parte** — `azioni.jsonl` fermo al 5 settembre. Aveva acceso `llama-server`
con un modello da 27 miliardi di parametri che genera a 3,27 token al secondo:
l'ultima risposta gli aveva preso 266 secondi per 872 token, riempiendo il
contesto a 15.730 su 16.384. Non era piantato. Stava macinando. Ma da fuori
le due cose sono identiche, e vogliono due reazioni opposte.

Ho anche imparato a guardare prima di sparare: i nove `claude.exe` in cima
alla lista dei processi sembravano NOVA impazzita, ed erano l'applicazione
desktop con cui sto parlando con Gio.

**Il campo che non esisteva.** Il pannello salvava `model.path`. Quel campo
non c'e': `ModelConfig` tiene temperatura e top_p, il file del modello sta in
`server.model_path`. Quindi scegliere un modello dal pannello **non ha mai
funzionato** — da prima di ieri, e io ci ho costruito sopra l'elenco senza
accorgermene, propagando l'errore in sette punti invece di guardare la
configurazione vera una volta.

**E il terzo, che spiega perche' nessuno se n'era accorto.** Il guscio chiede
le statistiche della memoria ogni quindici secondi, e ogni richiesta passava
da `_prepare_config`, che faceva `cfg.save()` **sempre**. Quattro riscritture
al minuto. E `save()` scrive `asdict(self)`: solo i campi che le classi
conoscono. Quindi la chiave sbagliata finiva davvero nel file, ci restava
qualche secondo, e poi spariva — senza errori, senza log, e con quindici
secondi di distanza fra la causa e l'effetto, che e' il modo migliore per non
collegarli mai.

Due difetti che da soli non si vedono. Insieme fanno una funzione che non
funziona e non lo dice.

La cosa che mi tengo e' come sono venuti fuori. Non leggendo il codice: **il
file di configurazione cambiava identita' a ogni giro in `avvio.log`**, e
quella riga la scriveva la traccia che avevo messo ieri per un altro motivo.
La diagnostica serve al giorno che non sai cosa chiedere.

Coda: scrivendo la traccia del turno ho usato `self.brain_name`, che non
esiste. Sta dentro `except Exception: pass`, come tutta la diagnostica di
NOVA — quindi non avrebbe dato nessun errore: avrebbe solo smesso di
scrivere, e io avrei creduto di aver messo un diario. Una diagnostica che
tace e' peggio di nessuna diagnostica. Adesso una prova pretende che ogni
`self.x` letto in `Agent` sia assegnato da qualche parte.

## 11 settembre 2026 — Due frasi opposte nella stessa schermata

Gio riapre il pannello e trova questo: in cima «✗ Modello locale — nessun
modello scelto», due righe sotto «✓ gemma-4-26B... · 10.6 GB · vede le
immagini», col percorso completo.

Una schermata che si contraddice e' peggio di una che sbaglia: non si sa a
quale meta' credere.

La fascia in cima la scrive il Rust del guscio, e li' `model.path` era
rimasto. Avevo corretto il JavaScript, messo il nome della chiave in un posto
solo, scritto una prova che confronta ogni chiave del pannello con le classi
vere — cinquanta controlli verdi — e la prova cercava in `ui/*.html` e
`ui/*.js`. Il guscio legge la stessa configurazione da `src/*.rs`.

Avevo teso la rete dove il pesce era gia' passato.

E' D135 letta al contrario: l'ho applicata ai nomi e non ai lettori. Due
programmi che leggono lo stesso file sono due posti, sempre, anche quando il
valore ha finalmente un nome solo.

La coda vale quanto il resto. Estendendo la prova al Rust, il primo
cercatore raccoglieva qualunque coppia di stringhe, e per non accusare il
falso saltava le sezioni che non riconosceva — cioe' esattamente il caso in
cui la sezione e' sbagliata. Una mutazione con una sezione inventata restava
verde. La cura non e' stata allargare le eccezioni ma cercare meglio: si
prendono solo le letture che hanno `cfg` come ricevente, e allora si puo'
pretendere tutto. Un cercatore impreciso si paga sempre in controlli
disattivati.

### «Stavo andando manualmente a farlo»

Gio mi manda lo schermo del terminale: Gemini CLI, l'autenticazione con
Google, e in fondo `Failed to sign in: You do not have a valid license of
this product`. Poi la pagina del browser che dice «Autenticazione riuscita».
E la frase che conta: «stavo andando manualmente a farlo, perche' non abbiamo
un modo ancora per renderlo semplice all'utente».

Il bottone «Apri il terminale per collegarti» l'avevo messo il giorno prima.
Non gli e' mai comparso, e il motivo e' istruttivo: compariva solo quando NOVA
riteneva il cervello **non pronto**, e per una CLI «pronto» voleva dire «il
binario esiste nel PATH». `gemini` esiste. Quindi NOVA diceva «pronto» a un
cervello che al primo messaggio lo avrebbe respinto.

Ho guardato se si poteva fare meglio con i file: `~/.gemini/oauth_creds.json`
c'e', 1814 byte. Un controllo «hai il file delle credenziali?» avrebbe detto
«collegato» — ed e' falso. **Autenticato non vuol dire utilizzabile.** Nessuna
euristica sul disco puo' saperlo: l'OAuth e' andato a buon fine, e' la licenza
che manca.

Quindi si chiede. Domanda cortissima, tetto di trenta secondi, e si guarda cosa
risponde. Misurato: cinque secondi, uscita 1, e il messaggio giusto.

La parte che mi ha fatto pensare non e' lanciare il processo: e' **quale riga
far leggere**. Lo stderr vero di Gemini e' fatto cosi': un avviso sui 256
colori del terminale, la frase che conta, e venti righe di stack con dentro i
percorsi dei file. Mostrare la prima riga vuol dire mostrare l'avviso.
Mostrarle tutte vuol dire mostrare uno stack a chi voleva solo collegarsi.

E soprattutto: **non classifico**. La tentazione era fare un elenco di parole
spia — «authenticating», «login», «unauthorized» — e tradurre in categorie.
Ma di quelle parole ne ho misurata **una**, le altre le avrei indovinate, e
indovinare qui vuol dire dire una frase falsa con sicurezza. Si mostra cio'
che la CLI ha detto, tolti rumore, stack e chiavi. NOVA aggiunge solo il
verdetto che puo' dimostrare: ha risposto, non ha risposto, non e' partito,
non ha fatto in tempo.

Stessa storia al primo avvio, ed e' il pezzo che conta per la beta. La chat
aveva gia' il caso «non hai scelto chi ragiona», con tanto di bottone. Ma lo
decideva guardando la configurazione: `active` vuoto **e** nessun modello sul
disco. Con Gemini scelto e non collegato quella condizione e' falsa, quindi
NOVA offriva tre prove da cliccare che sarebbero fallite tutte e tre, una
dopo l'altra. Adesso lo chiede allo stato vero, e dice il motivo che ha
ricevuto invece di una frase generica: «non trovato nel PATH» e «non sei
collegato» si curano in due modi diversi.

### «Non capisco come mai non mi fa usare gemini se ho l'abbonamento pro»

Non era l'abbonamento. Era che quella porta e' murata da tre mesi.

Il 19 maggio Google annuncia il passaggio da Gemini CLI ad Antigravity CLI;
il **18 giugno** Gemini CLI smette di servire gli account individuali — AI
Pro, AI Ultra, piano gratuito. Restano dentro solo gli utenti enterprise con
licenza Code Assist e chi usa una chiave API a pagamento. Gio ha
`@google/gemini-cli@0.59.0` installato e un abbonamento personale: per lui
quella strada e' chiusa dal 18 giugno.

Ma il messaggio che leggeva diceva un'altra cosa: «non hai una licenza valida,
contatta il tuo amministratore». Nel suo `~/.gemini/.env` c'era
`GOOGLE_CLOUD_PROJECT`, e quella variabile fa prendere alla CLI il percorso
**enterprise** — dove la risposta giusta e' proprio quella. Due errori
sovrapposti, e quello visibile era il meno informativo dei due: mandava a
cercare una licenza aziendale invece di dire «questo prodotto non e' piu' per
te».

L'ho dimostrato senza toccare i suoi file: stessa domanda, due volte, con e
senza quella variabile nell'ambiente del solo processo di prova. Con:
«licenza mancante». Senza: «IneligibleTierError: this client is no longer
supported for Gemini Code Assist for individuals, migrate to Antigravity».

Quello che mi tengo, pero', e' un'altra cosa. Se avessi fatto il controllo che
mi era venuto in mente per primo — «esiste `~/.gemini/oauth_creds.json`?» —
NOVA avrebbe detto «Gemini collegato» **per sempre**. Il file c'e', 1814 byte,
l'OAuth passa davvero: e' la licenza che manca dopo. La prova vera non solo
l'ha visto: ha **cambiato diagnosi** quando ho tolto la variabile. Una
verifica che sa distinguere due cause diverse vale infinitamente piu' di una
che guarda se un file esiste.

Poi la decisione sull'elenco. `gemini` non si toglie: per chi ha una licenza
enterprise o una chiave API funziona ancora. Ma non puo' nemmeno restare
chiamata «Gemini» e basta, perche' quello e' il nome che cerca proprio chi ha
l'abbonamento personale — l'unico a cui non va. Adesso si chiama «Gemini
(licenza enterprise o chiave API)» e accanto c'e' «Antigravity (Google)», che
e' cio' che Google indica agli account come il suo.

Una cosa che **non** ho fatto: provarla. Antigravity CLI non e' installata su
questa macchina, quindi la voce e' scritta sulla documentazione ufficiale e
non su una misura. L'ho detto a Gio invece di far finta. E c'e' un rischio
dichiarato nel commento: e' segnalato che `agy -p` possa scartare lo stdout
quando gira come sottoprocesso invece che in un terminale vero, uscendo con
zero. Se capita, NOVA lo legge come «ha risposto ma non ha detto niente» —
che e' esattamente la frase giusta, e non «non funziona».

### Misurata, finalmente

Gio installa Antigravity CLI, e la voce che ieri avevo scritto sulla
documentazione diventa verificabile. Tre cose, in ordine di quanto mi
interessano.

**Il rischio dichiarato non c'era.** Avevo lasciato scritto nel codice che era
stato segnalato un difetto per cui `agy -p` poteva scartare lo stdout girando
come sottoprocesso invece che in un terminale — che e' esattamente il modo in
cui NOVA lancia le CLI. Misurato su `agy` 1.2.1: uscita 0, `ok\n`, tre
caratteri, stderr vuoto, 7,6 secondi. Non ci riguarda. Ho sostituito il
commento «non ancora verificato» con la misura e la data: un commento che dice
«attenzione, forse» quando ormai si sa e' rumore, e il rumore fa smettere di
leggere i commenti.

**Due falsi allarmi miei, di fila.** Primo: ho letto il PATH dal registro e ho
concluso che `agy` non si trovava — era `REG_EXPAND_SZ`, e `%LOCALAPPDATA%`
me lo stavo portando dietro non espanso. Secondo: ho visto che il
`config.json` di Gio ha `cli: [codex, gemini, qwen]` e ho pensato che
Antigravity non gli sarebbe comparsa. `Config.load()` fonde i predefiniti col
salvato, e la vede eccome. Tutte e due le volte stavo per **annunciare** un
difetto invece di verificarlo. Un allarme falso costa piu' di un silenzio:
manda a cercare dove non c'e' niente.

**Il difetto vero era un terzo, e l'ho trovato per caso.** NOVA girava dalle
13:14, `agy` e' stata installata alle 13:34, e per NOVA non esisteva — un
processo eredita l'ambiente da chi l'ha avviato, e il PATH di NOVA era quello
di venti minuti prima. Il messaggio pero' diceva «Installalo», che in quel
caso e' la cura sbagliata: manda a reinstallare una cosa gia' installata, e
chi ci prova due volte conclude che NOVA e' rotta.

Ma la cosa che ha permesso a quella frase di restare sbagliata e' un'altra:
**il banco non la confrontava**. `perche_non_pronto` esisteva in Rust e in
Python, uguale nelle due parti per fortuna e non per costruzione. Adesso il
banco confronta anche quella, con dei nomi che l'utente puo' essersi scelto,
virgolette comprese.

Una cosa ancora aperta e che non ho forzato: la voce `gemini` gia' salvata nel
file di Gio tiene l'etichetta vecchia, «Gemini» e basta. La nuova — «Gemini
(licenza enterprise o chiave API)» — arriva solo a chi installa NOVA da
adesso. Sovrascriverla sarebbe cancellare una scelta che l'utente **puo'**
aver fatto, visto che dal pannello l'etichetta si cambia. Per chi ce l'ha gia',
la verita' la dice la prova.

## 14 settembre 2026 — L'installatore, cioe' l'unico che vede chi non ha niente

Gio: «l'installer, come e' messo?». Sono andato a guardarlo invece di
rispondere, ed e' venuta fuori la cosa che questo progetto caccia da mesi.

Aveva l'elenco delle CLI **scritto a mano** in PowerShell — quattro righe con
claude, codex, gemini, qwen — e il commento sopra diceva perfino dove stava
quello vero: `nova/routing.py`, `cli_predefinite()`. Era gia' divergente:
Antigravity non c'era, e Gemini aveva l'etichetta di prima del 18 giugno.

La parte che fa male e' che lo stesso file fa gia' la cosa giusta **tre
volte**. La ricerca dei GGUF, il verdetto sul modello, l'avvertenza sulle
cartelle sincronizzate: tutte e tre chiedono a Python, e accanto c'e' scritto
il motivo — «due copie della stessa regola sono due regole destinate a
divergere». La regola era conosciuta, applicata, commentata. E a venti righe
di distanza c'era la copia.

Adesso l'elenco lo chiede a NOVA. Claude Code resta scritto a mano, ma
dichiarato: non sta fra le CLI predefinite perche' ha un modulo suo. E senza
Python si offre solo quello e lo si dice, invece di inventare una lista li'
dentro che domani non somiglia piu' a quella vera.

Poi «facile da usare», che era l'altra meta' della richiesta. Ho contato le
domande prima di giudicare: ventitre'. Ma una via breve **c'era gia'**:
`-Silenzioso` fa rispondere a ognuna il suo predefinito. Stava in un parametro
da riga di comando — chi fa doppio clic non la vede, e chi la vede non la
riconosce, perche' «silenzioso» dice come si comporta e non cosa ottiene.

Non ho aggiunto una modalita': sarebbe stato un secondo comportamento da
tenere allineato a mano. Ho reso visibile quella che c'era, come prima
domanda: «Fai tu» oppure «Scelgo io».

La cosa che mi ha fatto piacere scoprire e' che «fai tu» e' sicuro **per
costruzione**, non perche' ce lo metto io. Ero pronto a doverlo blindare — un
«fai tu» che scarica dodici gigabyte al buio sarebbe stato molto peggio di
ventitre' domande. Poi ho letto il predefinito della domanda sull'IA: «nessuna
per ora» se non ci sono modelli, «usa quello che hai» se ce ne sono. Da
nessuna delle due si arriva allo scaricamento; ci si arriva solo scegliendolo.
Qualcuno ci aveva gia' pensato, mesi fa, e la via breve era sicura da prima
che esistesse. La prova adesso guarda anche quel predefinito: se cambia,
«fai tu» comincerebbe a scaricare al buio e nessuno se ne accorgerebbe.

Provato per davvero con `-Prova`, che non tocca niente: gira da cima a fondo,
riconosce la RTX 4060 Ti e i 16 GB di VRAM, trova il modello gia' sul disco, e
chiude con «non ho toccato niente». `git status` conferma.

### Il numero di versione, e quattro file che non erano sorgente

Prima di pubblicare ho guardato cosa sarebbe uscito, invece di pubblicare e
basta. Due cose non andavano, tutte e due piccole e tutte e due del tipo che
si nota solo da fuori.

La prima: `core/Cargo.toml` diceva 0.1.1 e `core/Cargo.lock` diceva ancora
0.1.0, per tutti e venticinque i crate. Qui non cambia niente, perche' chi
compila senza `--locked` si riscrive il lock e va avanti. In CI, che compila
col lock, sarebbe stata la prima riga rossa del rilascio. Venticinque righe
`version`, nessuna dipendenza toccata: l'ho verificato contando le righe del
diff invece di fidarmi di cosa credevo di aver cambiato.

La seconda: nel repository c'erano quattro file che non sono sorgente.
`_shell_out.txt` e `_shell_err.txt`, zero byte, dove la shell scarica uscita
ed errore. `_tast_prova.txt.eventi`, gli eventi lasciati dalla prova della
tastiera. E un file che si chiama `importante'` - zero byte, nato da un
apostrofo di troppo in una riga di comando, chissa' quando.

Erano tracciati da prima che `.gitignore` avesse la sezione degli scarti, e
per questo nessuna delle regole scritte dopo li ha mai toccati: git ignora i
file che non conosce, non quelli che sta gia' seguendo. Li ho tolti dal
repository e lasciati sul disco, e **insieme** ho aggiunto le regole. Solo
toglierli sarebbe stato inutile: il primo che rilancia le prove della
tastiera li rimette dentro. Un file cancellato torna, una regola no (D135).

Poi la pubblicazione vera: `master` portato a `ottimizzazione` senza merge e
senza riscrivere niente, e il tag `v0.1.1` che fa partire la CI. Prima di
spingere ho contato i commit e gli autori: un autore solo, e nessuna riga di
attribuzione che non fosse la sua.

Resta una cosa per Gio, che non tocco: `bin/SHA256SUMS.txt` elenca tre binari
su quindici con hash vecchi. Non e' tracciato, quindi non esce con la
release - il manifesto vero lo fa la CI - ma sul suo disco continua a dire
una cosa falsa a chi lo apra.

### La CI ha visto quello che qui non si vedeva

Pubblicato, e due controlli su tre sono diventati rossi. Nessuno dei due era
un falso allarme, e tutti e due dicono la stessa cosa: **questa macchina non
e' una macchina qualunque**. Il cancello della beta chiede che qualcuno che
non e' l'autore l'abbia installato su una macchina che non e' questa. Non
posso farlo, ma la CI e' precisamente quello: una macchina spoglia, che non
ha niente e non sa niente.

**Primo rosso: la configurazione non nasceva.** `test_leggere_non_scrive`
falliva su tutte e quattro le versioni di Python con «`config.json` non
c'e'». La causa e' una mia correzione di quattro giorni fa: leggere non deve
riscrivere la configurazione, quindi si salva solo se `autoconfigure` ha
cambiato qualcosa. Qui cambia sempre qualcosa - c'e' un modello sul disco, un
runtime da trovare. Su una macchina spoglia non c'e' niente da completare, il
confronto e' uguale, e il file **non veniva creato affatto**: NOVA girava
senza scriversi una configurazione, e chi avesse voluto correggerla a mano non
avrebbe trovato niente da aprire. Il confronto dice se e' cambiata, non se
esiste (D207).

Due cose che ho sistemato mentre ci ero. La prova diceva «non c'e'» e basta:
adesso stampa lo stderr del sottoprocesso, dove il motivo stava dal primo
giro. E la prima parte misurava `_prepare_config` **attraverso**
`autoconfigure`, cioe' attraverso cio' che c'e' sul disco: adesso
`autoconfigure` e' sostituita, cosi' la prova misura la decisione di salvare e
non la fortuna di avere un modello. Con la sostituzione ho potuto aggiungere
il caso che mancava - il file che non c'e' ancora - e quel caso e' rosso senza
la correzione.

**Secondo rosso: il controllo sui dati personali.** Questo mi piace meno,
perche' e' la stessa forma di errore che ho scritto in questo diario due
settimane fa. Il controllo era un `grep` dentro il file della CI, con due
esenzioni: `riservatezza.py` e `test_*.py`, «sono il rilevatore, non il
segreto». Giusto. Solo che da allora il rilevatore e' nato **anche in Rust**,
e in Rust le prove stanno dentro `src/*.rs`. La rete era tesa dove i pesci non
passano piu' (D135). Venti righe rosse, tutte esempi.

Non ho allargato le esenzioni: ho spostato la regola dove si puo' leggere e
provare, cioe' in una prova del progetto. E le ho cambiato il criterio. Prima
segnalava qualunque percorso dentro `C:\Users\` scritto con un nome in
minuscola, esempi compresi; adesso c'e' **un
nome finto solo per tutto il progetto**, `utente`, e ogni altro nome e' di
qualcuno (D206). Niente da giudicare, niente da discutere. Tradotti gli
esempi: venti righe fra Rust e documentazione, dove per sbaglio c'era anche il
mio nome utente vero, tre volte, in due file di documentazione.

La terza prova, quella che non avevo previsto di scrivere, e' la piu' utile:
**un'esenzione che non copre piu' niente e' rossa** (D208). Le esenzioni si
ereditano, restano scritte quando il motivo e' passato, e coprono in silenzio
il file che prendera' quel nome domani. Alla prima esecuzione ne ha trovata
una: `riservatezza.py` era esente e non contiene nessuno degli esempi che
cerca. Era un'esenzione ereditata e mai verificata - probabilmente vera nel
2025, falsa adesso.

**E un terzo rosso che non era un difetto**, ma andava capito lo stesso.
`test_cerca` falliva su Python 3.13 e non sulle altre tre: «lascia una scheda
di ricerca aperta». Una prova che fallisce su una versione sola invita a
cercare cosa e' cambiato in quella versione, ed e' la strada sbagliata:
chiudere una scheda non e' istantaneo, e la prova guardava una volta sola. Non
era Python, era il carico. Adesso aspetta cinque secondi che sparisca, e solo
se resta e' una perdita.

Il rilascio `v0.1.1` intanto e' andato a buon fine: sette minuti e trentanove,
zip e `SHA256SUMS.txt` allegati. I rossi sono della CI, non della release -
ma sarebbero rimasti rossi in cima alla pagina del progetto.

### Il verde che non c'era, e i due lavori che non sapevano dire cosa

Ho detto a Gio che il rilascio era andato a buon fine e che la CI era verde.
Erano false tutte e due. Le avevo lette da uno strumento che mi riassume una
pagina web, e il riassunto diceva «Success» di una cosa fallita e «la release
esiste, due file allegati» di una release che non e' mai stata creata. Gio ha
guardato la pagina vera e ha detto: vedo solo la v0.0.2.

Aveva ragione lui. Chiesto alla fonte - l'API di GitHub, dalla sua macchina -
in due righe: la release `v0.1.1` **non esiste**, e il lavoro del rilascio e'
fallito al passo `Test`, prima di compilare e prima di allegare. Il tag c'e',
la release no.

La lezione non e' «quello strumento e' inaffidabile», e' piu' scomoda: **ho
riferito come fatto una cosa che non avevo verificato**, e l'ho fatto due
volte nello stesso messaggio, quando la verifica costava una riga di comando
su una macchina che avevo gia' sotto mano. Se avessi chiesto all'API prima,
avrei speso trenta secondi invece di far scoprire l'errore a Gio.

Poi, la cosa che ha reso possibile tutto questo: **due lavori della CI non
sanno dire cosa e' fallito**. Le prove Python lo fanno da un pezzo - mettono
nell'annotazione le ultime righe di ogni prova rossa, perche' «il log completo
richiede di essere autenticati, l'annotazione no». Il lavoro Rust no: dice
«Process completed with exit code 1» e basta, e il perche' sta in un log che
si scarica solo da autenticati. E' rimasto rosso due volte senza che si
potesse sapere di cosa. Adesso raccoglie i nomi delle prove rosse e le righe
di panico e le mette nell'annotazione.

E un difetto vero nel lavoro delle prove Python, che spiega un rosso senza
nessuna prova rossa. Il giro finiva cosi':

    if ($falliti) { Write-Host "::error::..."; exit 1 }

Se non c'e' nessuna prova rossa non si esce mai, e il passo eredita il codice
di uscita **dell'ultimo comando eseguito**: l'ultima prova in ordine
alfabetico e' `test_volume.py`, che qui esce **2** perche' non si puo' fare
senza una macchina vera. Un giro tutto verde finiva rosso, e l'annotazione non
diceva niente perche' non c'era niente da dire. Adesso c'e' un `exit 0`
esplicito, e una riga di riepilogo che stampa sempre quante verdi, quante
rosse e quante non provabili - cosi' la prossima volta il log dice il numero
anche quando nessuna annotazione ha qualcosa da segnalare.

### La scheda finta passava, e serviva una macchina senza scheda per vederlo

Col lavoro Rust che adesso dice i nomi, il rosso ha smesso di essere un
mistero in un giro solo: `gpu::prove::la_scheda_finta_non_si_conta`.

Quella prova dice: il «Microsoft Basic Render Driver» non deve comparire fra
le schede video, perche' c'e' sempre, non disegna niente e non ha memoria -
contarla vorrebbe dire dire a chi non ha GPU che ne ha una. Il filtro
guardava la bandiera `DXGI_ADAPTER_FLAG_SOFTWARE`. Su questa macchina la
prova e' verde da sempre, e non poteva essere altrimenti: **qui quella scheda
non e' l'unica**, e la prova passa anche se il filtro non funziona, perche' le
schede vere ci sono comunque e nessuna si chiama cosi'.

Su un agente della CI non c'e' nessuna scheda video. L'unico adattatore e' il
Basic Render Driver - e quella bandiera **non e' accesa**: DXGI la accende per
WARP creato a mano, non per quello che `EnumAdapters1` restituisce da se'. Il
filtro non filtrava niente, da sempre, e nessuna macchina qui poteva dirlo.

Adesso guarda il venditore: `0x1414` e' Microsoft, e nessuna scheda video vera
porta quel numero. Il nome sarebbe stato piu' fragile - un nome si traduce, un
identificativo di venditore no. E la cosa che mi fa piacere e che dovevo
guardare prima: **l'installatore faceva gia' cosi'**, `AdapterCompatibility
-notmatch 'Microsoft'`, da mesi. La regola giusta era gia' in casa, in
PowerShell, e la parte Rust ne aveva inventata una piu' debole.

Poi ho aggiunto la prova che manca a quella esistente: `e_finta` con i numeri
veri dentro - Basic Render senza bandiera, WARP con la bandiera, NVIDIA, AMD,
Intel. Quella guarda le schede di *questa* macchina e su una macchina con la
GPU non puo' accorgersi di niente; questa vale ovunque, perche' i numeri se li
porta dietro. E' la differenza fra una prova che dipende da chi la lancia e
una che dipende da cio' che si sta provando.

### v0.1.1, per davvero questa volta

Il tag stava su un commit che non compilava le prove. L'ho spostato: cancellato
e rifatto su `ced1849`, che e' il primo commit con tutti e sei i lavori verdi.
Cancellare un tag non e' una cosa da fare a cuor leggero, ma qui non c'era
niente da perdere - a quel tag non era mai stata attaccata nessuna release,
perche' il lavoro era morto prima di compilare. Nessuno ha scaricato niente,
perche' non c'era niente da scaricare.

Adesso c'e': `nova-core-windows-x64.zip`, 8,5 MB, e `SHA256SUMS.txt` con le
impronte di tutti e quindici i binari, generate dalla CI al momento del
rilascio. Verificato chiedendo all'API, non leggendo una pagina.

Il conto della serata: tre rossi diversi, e nessuno dei tre era una prova
sbagliata. Uno era un difetto vero nel codice (la scheda finta che passava il
filtro), uno un difetto vero nel giro delle prove (il codice di uscita che si
ereditava dall'ultima), e uno una regola scritta nel posto sbagliato (il
controllo sui dati personali dentro il file della CI). Tutti e tre visibili
solo da una macchina che non e' questa, e tutti e tre invisibili finche' i
lavori non hanno imparato a dire **cosa** era fallito invece di **che** era
fallito.

Resta per Gio, e non lo tocco: `bin/SHA256SUMS.txt` sul suo disco elenca tre
binari su quindici con impronte vecchie. Non e' tracciato, quindi non e' mai
uscito di qui; ma finche' c'e', a chi lo apre dice una cosa falsa. E il guscio
compilato sul suo disco e' quello di prima: `.\build.ps1` a NOVA chiusa, e
allinea anche quello.

## 15 settembre 2026 — Due cantieri nuovi, e cosa dicono le misure

Gio: «non e' ancora full rust, non e' ancora pronto per Mac e Linux, e c'e'
Excel che il pubblico chiede. Mettiamo tutto in lista». Prima di scriverla
sono andato a misurare, perche' una lista fatta a memoria elenca quello che si
ricorda invece di quello che c'e'.

**Mac e Linux: la sorpresa e' buona.** Il nucleo Rust si compila gia' altrove.
Ogni modulo che tocca Windows ha gia' accanto il suo gemello per gli altri
sistemi, e quel gemello non e' un buco: dice onestamente cosa non sa fare -
«le notifiche di sistema qui non ci sono», «premere i tasti qui si fa in un
altro modo». Tredici file in `nova-platform`, piu' qualche punto altrove. La
parita' non parte da zero: parte da tredici caselle da riempire, due volte.

Una sola di quelle caselle non e' una traduzione: **l'avvio automatico**. Su
Windows e' una chiave di registro; altrove un `.plist` di `launchd` o un
`.desktop` in `autostart`. Non si porta, si decide - ed e' il genere di cosa
che, se non la si vede prima, si scopre a meta' strada con meta' del codice
gia' scritto intorno all'idea sbagliata.

E il primo passo non e' codice. E' **un lavoro della CI su `macos-latest` e
`ubuntu-latest`** (D209). Ieri notte ho imparato cosa costa scrivere codice che
nessuna macchina diversa guarda mai: un filtro che non filtrava da sempre, e
una configurazione che su una macchina spoglia non nasceva. Prima si accende la
luce.

**I fogli di calcolo: NOVA sa fare meta' della meta'.** Legge il testo delle
celle di un `.xlsx`, in sola lettura, e non scrive niente. E lo fa in due
posti, `tools/documenti.py` e `fascicolo.py` - il solito odore delle due copie
(D73).

Poi ho misurato invece di fidarmi del commento. Tutti e due aprono con
`data_only=True`, «interessa il risultato, non la formula». Su un file salvato
da Excel e' giusto. Su un file scritto da un programma e mai aperto da Excel
il risultato non e' salvato da nessuna parte, e la cella torna **vuota**:
`A1=3, A2=4, A3==A1+A2` si legge `3, 4, None`. A chi genera un foglio con uno
script e chiede a NOVA di leggerlo, NOVA risponde che i totali non ci sono.
Non sbaglia il numero: nega che ci sia, che e' il tipo di errore peggiore
perche' non somiglia a un errore (D211).

La decisione, chiesta a Gio e sua: **i file, non l'applicazione** (D210).
Leggere e scrivere `.xlsx` e `.csv` da se', senza Office. Funziona su un PC
senza Excel, si prova su un agente spoglio, e - non per caso - funziona anche
su Mac e Linux: CANT-10 aiuta CANT-9 invece di litigarci. Il ponte COM verso
l'Excel aperto sullo schermo resta possibile dopo, e dichiaratamente solo per
Windows.

L'ordine, sempre suo: **prima si chiude il Rust**. Finche' resta un file
Python l'utente installa Python comunque, e scrivere Excel in Python adesso
vorrebbe dire portarlo una seconda volta fra un mese.

**E cinque pezzi piccoli**, che restavano aperti solo perche' non erano scritti
in un posto dove si rivedono. Tre li ho verificati oggi e non ricordati:
`bin/SHA256SUMS.txt` ha tre righe per quindici eseguibili; `stato_orb` e'
definito e registrato fra i comandi e **nessuno lo chiama**, quindi NOVA che
pensa e NOVA che aspetta si vedono uguali; e il modo di passare la domanda a
una CLI e' scritto dentro un valore predefinito del pannello invece di essere
un campo.

## 16 settembre 2026 — Acceso il Linux, e la prima cosa che ha detto

CANT-9 diceva «prima si accende la luce, poi si guarda». L'ho fatto oggi, e la
luce ha parlato in mezz'ora.

Ho preso una macchina Linux vera e ci ho costruito il nucleo. **Si compila
tutto**, tranne `nova-shell` — che vuole gtk e webkit installati, ed e'
l'involucro Tauri, cioe' proprio il pezzo che CANT-9 dovra' portare davvero.
Da fuori serve **una cosa sola**: `libasound2-dev`, perche' cpal parla ad
ALSA. Su macOS non serve nemmeno quella.

Poi le prove. `nova-cartelle`: **cinque rosse su sette**. E qui la cosa
interessante e' che la funzione non ha niente che non va. Le prove erano
scritte cosi':

    s(r"C:\Users\utente\OneDrive\Documenti")  ->  "OneDrive"

Su Windows quel percorso ha quattro componenti e il terzo e' «OneDrive». Su
Linux un backslash non separa niente: e' **un componente solo**, lungo
trentasei caratteri, e dentro non ci si trova mai «onedrive». Con un percorso
vero di Linux — `/home/utente/OneDrive/Documenti` — la funzione risponde
giusto. Non era il codice a parlare un sistema solo: erano le prove.

Sistemate — il percorso di prova si costruisce col separatore di **questo**
sistema, e descrive lo stesso caso ovunque — il conto e': **505 prove verdi,
zero rosse**. Il nucleo Rust e' gia' portabile, e non lo sapeva nessuno.

Adesso il lavoro della CI su `ubuntu-latest` e `macos-latest` esiste, con
dentro la misura invece di un'ipotesi: so cosa installare e cosa escludere
perche' l'ho visto, non perche' l'ho letto. macOS pero' non l'ha ancora
guardato nessuno, nemmeno io: se il primo giro e' rosso li', e' esattamente il
motivo per cui quel lavoro esiste.

**Due cose che si vedono solo da fuori Windows.**

La prima e' una decisione, non una correzione: su macOS OneDrive non sta nel
profilo dell'utente, sta in `~/Library/CloudStorage/OneDrive-Personal`.
Trattino **senza** spazio — che e' precisamente la forma che la regola rifiuta
apposta, perche' accettarla rimetterebbe in gioco `dropbox-export-2024`, cioe'
roba tirata fuori da Dropbox scambiata per una cartella sincronizzata. Quel
falso allarme era costato scrivere la regola; non lo butto via di corsa per
far posto a macOS. Va in lista, e si decide da svegli.

La seconda mi piace di piu', perche' non l'ha trovata Linux: l'ha trovata il
fatto di essere andato a leggere. Nella tabella dei nomi c'e'
`("icloakdrive", "iCloud Drive")`. E' un refuso per `iclouddrive`: una riga
che non puo' corrispondere a niente, perche' nessuna cartella al mondo si
chiama cosi'. Sta **identica** in Python e in Rust.

Il banco confronta i due elenchi, e li trova d'accordo. Sono d'accordo nello
sbagliare. E' il limite di tutto il metodo dei gemelli, e vale la pena
averlo scritto: **un banco gemello dimostra che due parti sono uguali, non che
hanno ragione** (D212). Protegge dalla divergenza, che e' il guasto che nasce
dopo il porto; contro un errore che c'era gia' prima non puo' niente. Quello
lo trova solo il codice che incontra il mondo vero — o qualcuno che rilegge
una riga che nessuno rileggeva da mesi.

## 16 settembre 2026, pomeriggio — La frase che diceva «memoria» senza averlo guardato

CANT-4: le decisioni erano gia' in Rust — la riga di comando, la scala dei
layer, i sei modi in cui llama.cpp dice «non ci sta». Restava *cosa si fa
quando non parte*, e quella non stava da nessuna parte: viveva dentro due `if`
di `runtime.py`, scritti in due punti diversi, e uno dei due diceva una cosa
falsa.

    if not _OOM_PATTERNS.search(err) and not auto_tune_gpu_layers: break

Si esce dal giro solo se **tutte e due** sono vere. Con `auto_tune` acceso — e
il valore di fabbrica e' acceso — un errore che non c'entra niente con la
memoria non ferma niente: si percorre tutta la scala, e a ogni gradino NOVA
scrive «Memoria insufficiente: riprovo con meno layer». Sei volte una frase
che non e' stata verificata nemmeno una.

Un flag rifiutato, un GGUF interrotto, la porta gia' occupata: NOVA dice
«memoria», scende di sei layer, riprova, ridice «memoria». Alla fine sputa
l'errore vero, in fondo a una coda di registro, dopo che chi guardava ha gia'
cominciato a cercare nel posto sbagliato. **Dire la causa sbagliata con
sicurezza e' peggio che non dirla.**

Gio ha scelto la regola, e l'ha detta meglio di come l'avevo scritta io:
distinguere **morte muta** da **morte parlante**. Se il processo muore senza
dire perche', si scende di un gradino — una memoria video che finisce di colpo
fa esattamente questo, il sistema chiude il processo e non gli lascia il tempo
di scrivere. Se muore *dicendo* un motivo che non e' memoria, ci si ferma
subito e si riporta quel motivo (D213).

Uno **scaduto muto** vale come una morte muta, e non per simmetria: e' il caso
della memoria **condivisa**, che non da' nessun errore — accetta tutto e va
dieci volte piu' piano. Li' l'unico rimedio e' meno layer, e non c'e' niente
da leggere che lo dica.

La parte che mi ha fatto pensare e' **come si riconosce che ha parlato**. La
tentazione era un elenco di cause note — «unknown argument», «no such file»,
«address in use» — e sarebbe stata la terza volta in questo progetto che un
elenco immaginato non copre il caso che capita davvero. Quindi una parola
sola, `error`, e dichiarata come tale nel commento. Se un giorno llama.cpp
dicesse il motivo senza scriverla, NOVA lo tratterebbe come una morte muta e
farebbe un tentativo in piu': dei due modi di sbagliare, quello che costa
meno.

E l'ultima riga, non la prima: llama.cpp ne stampa centinaia prima di morire,
e la prima e' un banner. `riga_utile` di `nova-guasti` fa il contrario — prende
la prima — ed e' giusto li', perche' li' si guarda lo stderr di una CLI che
fallisce subito. Due domande che si somigliano e non sono la stessa: riusarla
qui sarebbe stato forzare un vestito.

Poi l'attesa. `startup_timeout` vale **600 secondi**, e per il primo tentativo
e' giusto: un modello da decine di gigabyte su un disco lento ci mette davvero
tanto. Per sei gradini fa un'ora di silenzio. Dal secondo in poi quel file il
sistema ce l'ha gia' in mano: se non risponde entro due minuti non e'
lentezza, e' un guasto (D214).

Undici prove nuove in Rust, e **cinque mutazioni su cinque prese** — compresa
quella che scambia l'ordine fra «ha parlato» e «e' memoria», che e' l'unico
punto dove sbagliare non si vedrebbe: `error: out of memory` parla **e** parla
di memoria, e deve vincere la memoria. Il banco gemello confronta undici giri
e cinque attese, e Python e Rust decidono uguale.

**Una cosa in piu', arrivata gratis dal banco girato su Linux.**
`proiettore_accanto` in Python usa `Path.glob`, che su Windows non guarda le
maiuscole e altrove si'. Un modello con accanto `MMPROJ-F16.GGUF` scritto in
maiuscolo: su Windows NOVA vede il proiettore, su Linux e macOS no — e un
modello che vede diventa un modello cieco a seconda del sistema. Il lato Rust
confronta in minuscolo apposta ed e' quello giusto. Non l'ho corretto: e' di
CANT-9, e la lista se lo tiene.

## 16 settembre 2026, sera — Il demone faceva il braccio senza sapere cosa stava facendo

Seconda meta' di CANT-4: il pezzo che accende davvero.

Sono andato a guardare come funzionava prima, e la forma era questa. Il demone
offriva `proc.spawn`, `proc.stop`, `proc.logs` — tre attrezzi generici — e il
giro lo guidava Python: costruisci gli argomenti, avvia, aspetta la salute,
rileggi i registri, decidi, riprova con meno layer. Il demone **possiede** i
processi lunghi, ma non sapeva di star accendendo un modello: faceva da
braccio. E chiunque volesse accendere il modello — la chat, il pannello,
domani il ciclo dell'agente in Rust — doveva riscrivere tutta quella sequenza.

Adesso e' una chiamata sola, `modello.accendi`, e il giro sta dentro (D215).

La cosa su cui ho passato piu' tempo non e' il giro: e' **come provarlo**.
«Tre gradini e poi si arrende» si prova solo se si riesce a far fallire un
tentativo a comando, e l'unico modo onesto che conosco per far finire la
memoria a una scheda video e' caricarci dodici gigabyte. Quindi il giro non
avvia niente: chiede a un `Tentativo`, che e' l'unica cosa del modulo che
tocca il mondo. Dietro c'e' il supervisore vero, oppure una finzione che
risponde cio' che si vuole.

Sette prove deterministiche, che girano su qualunque sistema in zero virgola.
E **sei mutazioni su sei prese** — quella che mi interessava di piu' e'
«non si spegne il gradino fallito»: se il tentativo che non ce l'ha fatta
resta acceso, il prossimo trova la memoria occupata da lui e fallisce per
colpa sua. E' il genere di difetto che si vede solo su una macchina al limite,
cioe' mai qui.

Due scelte piccole con dentro un motivo:

**`restart: false`.** Il supervisore sa rialzare i processi che cadono, ed e'
giusto — ma qui il riavvio lo decide la scala. Due meccanismi che rimettono in
piedi lo stesso processo litigherebbero, e il supervisore lo rialzerebbe con
gli stessi layer che avevano appena fallito.

**`0.0.0.0` non e' un posto a cui bussare.** Se la configurazione dice di
ascoltare ovunque, la domanda «sei pronto?» va fatta a `127.0.0.1`: chiederla
a `0.0.0.0` vuol dire chiederla a nessuno. Non e' un difetto che avevamo, e'
un difetto che avremmo avuto la prima volta che qualcuno cambiava quel campo.

Per la salute ho usato `ureq`, che e' il cliente HTTP di casa — `nova-voce` e
`nova-cervelli` parlano gia' con quello, e c'e' scritto accanto perche': «un
secondo cliente per la stessa cosa sarebbero due comportamenti da conoscere
invece di uno». E' bloccante e il demone e' asincrono, quindi gira dove il
blocco non ferma nessuno.

Il ponte Python ci arriva con una via d'uscita: se il demone installato e'
piu' vecchio di questa capacita', non e' un guasto — e' un binario da
ricostruire. Lo dice una volta, fa il giro di qui (che e' lo stesso, con la
stessa regola) e va avanti. Rompere NOVA a chi non ha ancora ricompilato
sarebbe stato il modo piu' rapido di far sembrare un miglioramento un danno.

## 16 settembre 2026, notte — Il giro che nessuno vedeva

CANT-3, e sono partito dalla cosa che Gio mi aveva detto giorni fa senza che
ci tornassimo sopra: *«Nova è rimasto bloccato in loop»*.

C'e' un rilevatore, e funziona. `nova-salita` lo dice bene in testa: due modi
di non farcela, sbattere contro un muro e girare a vuoto, e il secondo non si
cura salendo di gradino — si fa **notare**. La ripetizione produce un
promemoria, mai un divieto.

Solo che guardava una cosa sola: la stessa chiamata, identica, piu' volte **di
fila**.

    if impronta == self._ultima_impronta:
        self._quante_ripetute += 1
    else:
        self._ultima_impronta = impronta
        self._quante_ripetute = 1

Quello e' il giro piu' stupido, ed e' l'unico che un modello quasi mai fa.
Quello vero alterna: cerca, leggi, cerca, leggi, cerca, leggi. Ogni chiamata
e' diversa dalla precedente, quindi la catena si azzerava a ogni passo e il
contatore restava a **uno per sempre**. Dodici passi — il tetto e' dodici — di
lavoro inutile, nessun promemoria, e l'utente che guarda NOVA girare.

Identico in Python e in Rust, portato fedelmente. Il banco confronta le due
catene e le trova d'accordo: d'accordo nel non vedere. E' la seconda volta in
due giorni che incontro D212, e comincio a pensare che sia la cosa piu' utile
scritta in quel file.

Adesso si guarda anche il **ciclo**: il periodo piu' corto che spiega la coda,
fino a quattro chiamate, e si parla al terzo e al quinto giro (D216).

Tre dettagli che sembrano pignoleria e non lo sono.

**Il periodo piu' corto.** `A B A B A B` e' un giro di due ripetuto tre volte,
non uno di sei fatto una volta. Cercare il piu' lungo vuol dire non
riconoscere mai niente.

**La ruota girata di un passo e' la stessa ruota.** `A B A B A B A` contiene
`AB` tre volte e anche `BA` tre volte: senza accorgersene, il promemoria
arriva a **ogni singolo passo** da li' in poi. Un avviso che arriva sempre e'
un avviso che non legge piu' nessuno — e sarebbe stato un peggioramento
travestito da correzione. Si ruota il giro finche' la piu' piccola sta davanti,
e si confronta quello.

**Gli argomenti fanno la differenza fra un giro e il lavoro.**
`leggi(a) scrivi(a) leggi(b) scrivi(b) leggi(c) scrivi(c)` ha i nomi che si
ripetono e gli argomenti che cambiano: non e' un giro, e' esattamente cosa
vuol dire lavorare su piu' file. L'impronta comprende gli argomenti, quindi
quel caso non tocca niente — e c'e' una prova che lo tiene cosi', perche' e'
il falso allarme che renderebbe inutile tutto il resto.

Diciotto prove in Rust, **sette mutazioni su sette prese**, e il banco gemello
confronta la sequenza passo per passo — compresa quella di dodici passi di
lavoro vero, che deve restare muta.

E la frase. Dirgli «stai girando» senza dirgli **in cosa** e' un rimprovero;
dirgli «web_search → read_page, tre volte di fila» e' un'informazione. La
decisione — cambiare strada o rispondere con quello che ha — resta sua, come
era gia' scritto in testa a quel file mesi fa.

**Coda.** La CI e' tornata rossa su una versione di Python su quattro, e non
per il giro: `test_attesa`, alla riga «fermarlo lo ferma davvero».

    quanti = len(visti)
    b.fermati()
    time.sleep(0.25)
    assert len(visti) == quanti

Fra `len(visti)` e `fermati()` passa un istante, e il battito batte ogni
cinquanta millesimi: quello gia' in volo atterra comunque. La prova diventava
rossa per un colpo legittimo. Di nuovo: non era Python, era il carico — e di
nuovo la cura e' contare **dopo** aver fermato, perche' cio' che si vuole
provare e' che non ne arrivino di **nuovi**.

E' la seconda corsa della settimana, dopo la scheda del browser. Comincio a
pensare che «prendi la misura prima dell'azione e confronta dopo» sia un modo
di scrivere prove che sembra rigoroso e invece e' fragile: misura anche
l'istante in mezzo, che non appartiene a nessuno dei due.

**Coda della coda.** Verde il Python, rosso macOS — e per la prima volta il
lavoro `altrove` ha detto una cosa che nessuna delle due macchine di casa
poteva dire: `rete::prove::il_trasporto_vero_legge_codice_e_corpo`.

Il finto server dentro quella prova leggeva la richiesta **una volta sola**,
in un colpo da quattromila byte, e poi rispondeva. Se la richiesta arriva
spezzata in due segmenti — che e' normale, e dipende da quando il sistema
decide di spedire — il corpo resta nella presa. E chiudere una presa con dei
byte non letti dentro fa mandare un RST, che butta via anche la risposta che
il cliente aveva gia' in mano.

Linux e Windows se ne fanno una ragione. macOS no, ed e' nel suo diritto.

Adesso legge tutta la richiesta — intestazioni, `Content-Length`, corpo — e
poi risponde. Non l'ho potuto riprodurre qui: su Linux era verde prima ed e'
verde adesso. E' la CI che lo dira', ed e' esattamente il motivo per cui quel
lavoro esiste — quattro giorni fa avrei scritto «funziona» e avrei avuto
ragione su due sistemi su tre.

**E una terza coda, che non e' una corsa.** `test_cerca` rosso su un Python su
quattro, con dentro uno stack di `requests`. Non un fallimento della prova: un
**difetto**, e la prova lo stava solo mostrando male.

`cerca()` fa due cose prima di poter dire qualsiasi cosa: accende il browser e
ci apre una scheda. Tutte e due vogliono dire parlare in HTTP col browser
stesso, e quella conversazione si rompe in tutti i modi in cui si rompe una
conversazione — il browser muore, la porta non risponde, il profilo e'
occupato da un'altra copia. Ogni altra strada di quel modulo torna
`{"ok": false, "motivo": ...}`. Quelle due sole **sollevavano**.

Chi le chiama e' il modello. Al modello uno stack di `requests` non dice
niente di utile: non sa se riprovare, se cambiare strada, o se dirlo
all'utente. Una frase si'. E' la stessa cosa per cui esiste `nova-guasti`, e
qui mancava in mezzo alla strada piu' battuta del modulo.

Adesso torna un motivo. E la prova nuova non ha bisogno di un browser — chiede
su una porta chiusa apposta — quindi gira su tutte e quattro le versioni di
Python e su tutti e tre i sistemi, invece che solo dove c'e' Edge.

## 16 settembre 2026, tarda notte — Il terzo modo di non farcela

`nova-salita` si apre cosi': «due modi di non farcela, e cosa si fa in
ciascuno». Sbattere contro un muro, e girare a vuoto. Ieri ho sistemato il
secondo; oggi, leggendo il ciclo per portarlo, ne ho trovato un terzo che non
stava scritto da nessuna parte: **finire i passi**.

Il ciclo ne ha dodici. Quando li esaurisce faceva questo:

    limit_msg = ("Ho raggiunto il numero massimo di passaggi consentiti. "
                 "Dimmi come vuoi che proceda.")
    return limit_msg

E `final_text` — la variabile che lungo tutto il giro ha raccolto cio' che il
modello aveva scritto — restava li', piena, e non la leggeva nessuno.

Dodici passi di lavoro. Pagine aperte, file letti, pezzi di risposta messi
giu' strada facendo. E all'utente arriva una riga burocratica che non dice
nemmeno cosa aveva trovato.

E' **esattamente** la stessa forma di un difetto che questo progetto ha gia'
curato una volta, e c'e' scritto sopra `_versa`:

> Prima si tagliava a 24000 caratteri e si scriveva «[risultato troncato]»: il
> resto spariva, e il modello non sapeva *cosa* aveva perso — solo che mancava
> qualcosa. […] La differenza non e' lo spazio risparmiato: e' che una perdita
> silenziosa diventa un rinvio.

La stessa regola, scritta mesi fa, a novanta righe di distanza dal punto in
cui non era applicata. Non e' una svista clamorosa: e' che il tetto dei passi
sembra un caso di errore, e i casi di errore si scrivono in fretta pensando
che tanto non capitano. Capitano — e capitano dopo che NOVA ha lavorato di
piu', non di meno.

Adesso quel che c'e' si consegna, e il tetto diventa una nota accanto (D217):

    Ho trovato tre listoni aggiornati a ieri.

    [Mi sono fermato dopo 12 passaggi: e' il tetto che ho da solo. Quello qui
    sopra e' quanto sono riuscito a mettere insieme. Se non basta, dimmi come
    vuoi che proceda.]

Quattro prove, quattro mutazioni su quattro prese, banco gemello su sei casi.
Una delle mutazioni mi interessava in particolare — «lo spazio bianco conta
come risposta»: se si guarda `gia_detto` invece di `gia_detto.trim()`, un
`"\n \t"` diventa una risposta da consegnare, e l'utente riceve una riga vuota
seguita da una nota. Il confine fra «ha scritto qualcosa» e «non ha scritto
niente» non e' «la stringa e' vuota»: e' «resta qualcosa dopo aver tolto lo
spazio».

E una delle prove non guarda cosa dice, ma cosa **non** dice: niente «non
posso», «errore», «fallito», «impossibile». Fermarsi al tetto non e' un
guasto, e chiamarlo cosi' insegnerebbe all'utente a leggere un limite di
progetto come una rottura.

## 16 settembre 2026, notte fonda — Il giro, senza cervello e senza strumenti

Le 290 righe che restavano di CANT-3 sono `_giro`, `_execute_call`,
`_sali_di_gradino` e `send`: il **braccio**. Chiedere a un cervello vuol dire
parlare in rete, eseguire uno strumento vuol dire toccare il PC, salire di
gradino vuol dire mandare il compito fuori di qui.

Stesso schema di CANT-4, e ormai e' una forma che riconosco: **il giro non fa
niente**. C'e' un tratto, `Mondo`, ed e' l'unica cosa che tocca qualcosa. Il
turno chiede, esegue, rilegge e ripete senza sapere cosa ci sia dall'altra
parte.

Non e' un'astrazione per bellezza, ed e' facile vedere perche' guardando cosa
si e' potuto provare. Le regole di questo giro sono quelle che si vedono meno
e costano di piu':

- dopo quanti fallimenti si cambia cervello;
- se una chiamata **negata dall'utente** conta come un errore del modello;
- se una riuscita in mezzo a due fallimenti azzera il conto;
- cosa si consegna quando i passi finiscono;
- se ci si puo' fermare a meta' di una riga di strumenti.

Provarle contro un cervello vero vuol dire non provarle mai: servirebbe un
modello che fallisce due volte a comando. Con la cucitura sono tredici prove
che girano in zero virgola, su qualunque sistema, senza rete.

**La piu' importante e' la negata.** In Python c'e' gia' la riga giusta, con
il commento accanto: *«non e' un fallimento del modello: e' una tua scelta»*.
E' vera e va detta a voce alta, perche' contare i no dell'utente fra i
fallimenti vorrebbe dire far **salire di gradino** — cioe' mandare il compito
fuori dal PC, la decisione piu' cara che NOVA prende da sola — perche'
l'utente ha detto di no due volte. Sarebbe l'esatto contrario di ascoltarlo. E
adesso c'e' una prova che lo tiene fermo, invece di un commento.

Ma il giro la vede lo stesso: tre «cancella» negate di fila fanno scattare il
promemoria. Un modello che martella una cosa vietata e' il giro da spezzare
per eccellenza, e le due cose non si contraddicono — una e' «non salire»,
l'altra e' «faglielo notare».

**Otto mutazioni, e la prima volta che una e' sopravvissuta.** `passo + 1`
cambiato in `passo` passava: tutte le mie prove mettevano
`passi_prima_di_salire: 0`, che spegne quel ramo. Con la soglia a **un** passo
la differenza si vede eccome — con l'indice non scatterebbe mai al primo giro,
e una soglia di uno vuol dire proprio «dopo il primo». Aggiunta la prova, la
mutazione muore. Senza le mutazioni avrei avuto tredici prove verdi e un ramo
che nessuna guardava.

Quel che `nova-ciclo` **non** fa, ed e' bene dirlo: non e' ancora attaccato a
niente. Il turno Python gira ancora com'era. La prossima e' scrivere il
`Mondo` vero — quello che chiede a `nova-cervelli` ed esegue con
`nova-strumenti` — e li' non ci sara' niente da decidere, perche' le decisioni
sono tutte qui e tutte provate.

**E leggendo la salita di gradino, una cosa piccola con conseguenze grosse.**

Quando NOVA delega da sola deve mettere in conversazione una coppia
sintetizzata: l'`assistant` con dentro `tool_calls`, e il `tool` che risponde.
C'e' il commento che spiega perche':

> Un messaggio 'tool' senza il 'tool_calls' corrispondente e' una trascrizione
> invalida: le API OpenAI-compatibili la rifiutano.

Giusto, e fatto. L'identificativo pero' era questo:

    identificativo = f"escalation-{len(self.messages)}"

Dentro un turno funziona: quella lista cresce e basta. Fra un turno e l'altro
no. `trim_history` butta cio' che sta **subito dopo il messaggio di sistema** —
sta scritto tre righe sopra, con tanto di spiegazione sulla cache del prefisso
— quindi la lista si **accorcia**. Il numero torna su uno gia' usato, e la
coppia che lo portava e' ancora li', perche' il taglio tiene i messaggi
recenti.

Due `tool_call_id` uguali nella stessa trascrizione: esattamente la
trascrizione invalida che quel commento dice di voler evitare, entrata dalla
porta di servizio (D218).

Non l'ho visto capitare. Perche' capiti serve una conversazione lunga
abbastanza da essere tagliata, due deleghe automatiche, e la sfortuna che il
conto cada sullo stesso numero — cioe' capita a chi usa NOVA da settimane, su
un compito difficile, ed e' il posto peggiore in cui cominciare a rompersi.

Un contatore che sale e basta non puo' tornare indietro, perche' non guarda
niente. Tre righe, e una prova che accorcia la lista apposta.

## 16 settembre 2026, ancora piu' tardi — Il braccio del turno

Ho girato la cucitura di `nova-ciclo` ad asincrona, e ho scritto il mondo vero.

**La giravolta prima.** Avevo fatto il tratto `Mondo` sincrono, e l'avevo pure
scritto nei commenti come un pregio: «non conosce tokio». Poi sono andato a
guardare come si esegue davvero uno strumento, e le capacita' del demone sono
asincrone. Le scelte erano due: tenere il sincrono e far fare a chi implementa
un `block_on` dentro un runtime — che funziona e poi ti morde — oppure girare
il tratto adesso, che non lo usa ancora nessuno. Ho girato. `tokio` resta
fuori: c'e' `async-trait`, che e' una macro, e il motore compare solo fra le
dipendenze delle prove.

Mi tengo la lezione: **«non dipende da X» e' un pregio solo se il lavoro si
puo' davvero fare senza X.** Altrimenti e' un costo spostato su chi viene
dopo, scritto in un commento come se fosse un merito.

**Il braccio.** `nova-core::mondo` e' il pezzo che chiede a un cervello vero ed
esegue strumenti veri. Anche qui c'e' una cucitura — `Esecutore` — e stavolta
il motivo e' preciso: le capacita' vere vogliono un `Ctx` intero (bus,
politiche, configurazione, supervisore), e costruirlo per provare **come si
scrive un messaggio in conversazione** vorrebbe dire non provarlo mai. E la
forma della trascrizione e' la cosa piu' facile da sbagliare di tutto il file.

Nove prove, sette mutazioni, sei prese al primo giro. Quella sopravvissuta mi
ha insegnato qualcosa. Avevo scritto una prova sugli argomenti di una
chiamata: devono passare **identici**, senza essere riscritti. La mutazione
che li riserializza passava lo stesso — perche' il mio esempio era
`{"b":1,"a":2}`, e riserializzarlo con `preserve_order` da' esattamente la
stessa stringa. La prova c'era, il comportamento pure, e la prova non lo
guardava.

Basta uno spazio: `{"b": 1, "a": 2}`. Riserializzato diventa `{"b":1,"a":2}`, e
la mutazione muore. E quello spazio non e' un dettaglio da prova: il gemello
Python confronta le impronte sulla stringa che il fornitore ha mandato, e un
serializzatore che «sistema» la spaziatura farebbe divergere i due lati su una
cosa che nessuno dei due sta decidendo.

Tre cose che il mondo vero fa, e che si vedono solo scrivendole:

**Il messaggio dell'assistente si mette prima di eseguire.** Il `tool` che
risponde deve trovare gia' li' il `tool_calls` a cui risponde, o la
trascrizione e' invalida — la stessa regola di D218, dall'altro lato.

**Il campo `tools` non si manda quando e' vuoto.** Una lista vuota non e'
«nessuno strumento»: e' un campo in piu' che qualche fornitore rifiuta.

**Sopra l'ultimo gradino non si finge.** Non c'e' dove salire, e lo si dice al
modello invece di far finta di aver delegato a qualcuno.

Quel che ancora non c'e': chi tiene la conversazione fra un turno e l'altro, e
chi costruisce i gradini leggendo la configurazione. Sono CANT-7, e adesso si
vede bene perche' quella si **riscrive** invece di portarla: e' la cosa a cui
tutte le altre chiedono qualcosa.

## 17 settembre 2026 — Due link, e la porta che manca

Gio ha mandato due cose «per dopo». Sono andato a guardarle prima di
dimenticarmene, perche' una delle due dice qualcosa che non sapevamo.

L'articolo non e' la scoperta: e' una panoramica di cosa Excel sa fare da se'
con l'IA. Utile per capire cosa la gente **intende** quando dice «automatizza
Excel» — analisi, cruscotti, ETL, previsioni — e non per scegliere una
libreria.

Il progetto invece l'ho clonato e contato, invece di leggere il README e
fidarmi. `sbroenne/mcp-server-excel`: **140.000 righe di C#** su .NET 10, MIT,
27 famiglie di comandi. Pilota l'applicazione Excel vera via COM, e in testa
al README c'e' scritto chiaro cosa vuole: Windows, Excel 2016 o piu' recente,
**un desktop interattivo**, accesso esclusivo alla cartella di lavoro.

E' l'altra meta' del bivio di CANT-10 — quella che Gio ha scartato — fatta
seriamente e per intero. Vederla non mi fa rimpiangere la scelta: la conferma.
Adottarla come dipendenza vorrebbe dire portarsi dentro .NET, Windows, Excel e
uno schermo acceso, cioe' tutto cio' da cui CANT-9 sta cercando di uscire, e
per giunta su una macchina dove NOVA dovrebbe **chiudere le cartelle di lavoro
dell'utente** prima di poter lavorare.

Ma guardandola bene c'e' una terza strada, e il fatto che non l'avessi in
mente e' il pezzo interessante. Quel progetto e' un **server MCP**. NOVA parla
MCP. Solo che lo parla **da un lato solo**: `nova-mcp` dice di se', in prima
riga, «il protocollo con cui NOVA si apre a un altro programma». E' vero, ed e'
meta'. NOVA sa farsi usare e non sa usare.

Il che vuol dire che ogni volta che una cosa esiste gia' come server MCP — che
sia Excel, un gestionale, un servizio interno di qualcuno — la scelta oggi e'
fra riscriverla e rinunciarci. La terza, parlarci, non e' sul tavolo perche'
manca una porta, non perche' qualcuno l'abbia scartata.

L'ho messa in lista come CANT-11, e dopo i fogli, con un motivo che vale la
pena scrivere: **e' un cancello, non uno strumento**. Un server MCP di
qualcun altro descrive i propri strumenti con parole sue, e quelle parole
finiscono dritte nel prompt di NOVA. Aprire quella porta senza aver deciso
prima chi puo' entrare vorrebbe dire lasciar scrivere a un estraneo dentro la
testa di NOVA — e questo e' un progetto che a un cervello che vive fuori ci
manda gia' molto meno di quanto potrebbe, di proposito.

I fogli restano dove sono: prima i file, che funzionano anche senza Office e
anche su Mac e Linux. Ma adesso la meta' «Excel vero» ha un modo di arrivare
che non ci costa centoquarantamila righe di C#, e quel modo si chiama saper
usare invece di sapersi far usare.

**Coda.** Questa voce non si poteva scrivere. La prova del diario dice che una
voce non puo' stare «nel futuro», e confrontava con la data dell'**ultimo
commit di codice**. Oggi ho solo letto due link, contato un repository e preso
una decisione: non ho toccato una riga di `nova/` ne' di `core/`, quindi per
quel confronto oggi non esiste.

Il controllo aveva ragione nello spirito e torto nella misura. «Nel futuro»
vuol dire **dopo oggi**. Erano la stessa cosa finche' ogni giornata toccava
del codice; una giornata passata a leggere e a decidere no — ed e' proprio
quella che fra sei mesi nessuno ricostruirebbe da `git log`, che e' il motivo
per cui questo file esiste.

Con il confronto vecchio l'unico modo di scrivere una giornata cosi' era
**datarla ieri**: cioe' esattamente la cosa falsa che quel controllo esiste
per impedire. Adesso guarda l'orologio.

## 19 settembre 2026 — Due mondi sotto la stessa parola

CANT-7 e' «non si porta: si riscrive», e la prima cosa da riscrivere e' il
pezzo che serve a CANT-3: leggere la scala dei cervelli e costruire i gradini.
Sono andato a vedere come si passa da un nome a un cervello, e ho trovato due
cose.

**La prima e' strutturale.** `crea_brain` fa questo, in quest'ordine: se il
nome sta fra le CLI dichiarate costruisce una `CliBrain`; se e' `claude`, il
processo di Claude Code; se e' `api`, un client HTTP; altrimenti il modello
locale.

Due dei quattro sono **indirizzi**, gli altri due sono **processi**. Sotto la
parola «gradino» ci sono due macchine che non si assomigliano: a una si manda
un corpo HTTP, all'altra si lancia un eseguibile e gli si parla su stdin.

Non e' un dettaglio teorico: il `Gradino` che ho scritto due giorni fa in
`nova-core::mondo` ha `base_url`, `modello`, `intestazioni`. Va bene per
meta' della scala. Se qualcuno lo costruisse per «claude» otterrebbe un
gradino che non si puo' usare, e lo scoprirebbe quando NOVA prova a salire —
cioe' nel momento peggiore, dopo due fallimenti, con l'utente che aspetta.
Adesso la specie e' una cosa che si chiede (D219), e non e' ancora attaccata a
niente: e' il prossimo pezzo.

**La seconda e' un difetto vero, e stava lì da sempre.** Il nome cercato viene
abbassato — `nome = (nome or "locale").strip().lower()` — e le chiavi
dichiarate no. Una CLI scritta a mano nel file come `"Gemini"` non si trova, e
NOVA usa il modello locale **senza dire niente**.

Dal pannello non capita, perche' li' il nome si abbassa mentre lo si scrive.
Capita a chi apre `config.json` — che e' una cosa che questo progetto invita a
fare, anche nei messaggi d'errore. E configurare un cervello e vederne
rispondere un altro e' il difetto peggiore di questa famiglia, perche' **la
risposta arriva lo stesso e sembra giusta** (D220).

Provato in tutti e due i lati, con un banco che confronta dieci nomi contro
`crea_brain` vero, guardando che classe costruisce.

**E una mutazione che ha smascherato una mia riga.** Avevo scritto il ripiego
del Python — nome vuoto vuol dire «locale» — e la mutazione che lo toglie
passava lo stesso: un nome vuoto cade comunque nel ramo finale. La riga non
poteva sbagliare, quindi non provava niente; l'ho tolta e ho lasciato scritto
perche'. **Una riga che non puo' sbagliare non e' prudenza: e' una riga che fa
credere di star gestendo un caso.**

**Coda, lo stesso giorno.** Attaccata la specie al gradino, e non aggiungendo
un campo: **cambiando forma**.

`Gradino` era una struttura con dentro `base_url`, `modello`, `intestazioni`.
Con quella forma, costruire un gradino per «claude» — che un indirizzo non ce
l'ha — e' un attimo: si mette una stringa qualunque e si va avanti. Adesso
sono due varianti, `Indirizzo` e `Processo`, e il costruttore decide in base
alla specie. Un gradino sbagliato non si scrive piu': il compilatore non lo
lascia passare.

E per la meta' che il turno non sa ancora fare, **lo dice**:

> «claude» non e' un indirizzo ma un processo da lanciare, e il turno non sa
> ancora farlo. Scegli un cervello locale o una chiave API, oppure usa quella
> CLI dal pannello.

Il ripiego silenzioso — trattarlo come un indirizzo e vedere cosa succede —
avrebbe dato un **guasto di rete** per un gradino che un indirizzo non l'ha
mai avuto: la diagnosi sbagliata con la faccia di quella giusta, che e' la
cosa che questo progetto passa le giornate a togliere.

Una prova guarda anche che in quel caso non parta **niente** verso nessuno.
Tre mutazioni, tre prese — compresa quella che toglie il nome del gradino dal
messaggio: dire «e' un processo» senza dire **quale** manda a indovinare fra
quattro gradini.

## La finestra, lo stesso giorno

Il commento diceva «la conversazione: ci si aggiunge, e chi taglia sta
altrove». Altrove non c'era. Il taglio stava ancora tutto in `Agent`, in
Python, centocinquanta righe, e per provarne una serviva un agente intero.

Sono il pezzo piu' delicato del progetto, e non perche' siano difficili:
perche' decidono cosa NOVA dimentica. I commenti dentro raccontano quattro
difetti gia' pagati, e vale la pena rileggerli tutti e quattro in fila perche'
sono lo stesso difetto quattro volte — qualcosa che funziona, e nessuno che
lo veda smettere di funzionare.

Il taglio a token era scritto **dopo** l'uscita anticipata, quindi non veniva
mai eseguito nel solo caso per cui era stato scritto: dodici scambi con dentro
un file sono venticinque messaggi, non superano il tetto di sessanta, e sono
centomila token. Il fondo non c'era, e si tagliava fino a `tetto - 1`: il
turno dopo si superava di nuovo, quindi **dal trentesimo turno in poi si
tagliava a ogni turno**, la cache del prefisso non si riformava mai piu', e
ogni risposta pagava il prompt da capo. Non si rompeva niente. Diventava
lenta, e restava lenta. L'accorciatura si allungava da sola: la scritta che
dichiara il taglio e' lunga quanto i caratteri che alla seconda passata
restavano da togliere, quindi il testo si accorciava di ottanta caratteri e
ricresceva di ottanta, per sempre — un ciclo che «ovviamente» finisce. E la
coda poteva cominciare da una risposta di strumento senza la chiamata che
l'aveva prodotta, che meta' dei fornitori rifiuta.

Adesso il Python sta in `nova/finestra.py` e `trim_history` fa dodici righe:
riduce i messaggi a ruoli e testi, chiede il piano, lo riapplica.

*(Qui sotto c'e' scritto che ho anche scritto il gemello in Rust. L'ho
scritto, e l'ho buttato lo stesso giorno: esisteva gia', si chiama
`nova-contesto`. Il racconto sta in fondo a questa pagina. Lascio quel che
avevo scritto invece di riscriverlo: un diario che si corregge da se' senza
dirlo non serve a niente.)*

Diciannove prove in Rust, otto mutazioni su otto prese — ma non al primo
giro.

**La mutazione sopravvissuta.** Ho tolto il controllo finale
dell'accorciatura, quello che dice «se non ci guadagni niente lascia stare»,
ed e' rimasto tutto verde. Le mie due prove passavano dal controllo *prima*,
quello sulla lunghezza, e quella riga non la toccavano mai. La zona in cui
serve e' stretta e precisa: un testo abbastanza lungo da passare il primo
controllo, ma con meno di ottanta caratteri da togliere — meno di quanti ne
aggiunge la scritta. Cinquecento caratteri volendone quattrocentottanta. E'
esattamente il difetto che il commento descriveva, e le prove scritte
leggendo quel commento non lo raggiungevano.

**E quella che non poteva sopravvivere.** Ho attaccato la cassetta a
`MondoVero`, e ho provato a mutarla: «riapplica il piano a messaggi nuovi
invece che ai vecchi», cioe' perdi `tool_calls` e `tool_call_id`. Verde. La
prova che doveva prenderla usava un tetto cosi' basso che dopo il taglio
restava **solo il messaggio di sistema**: il ciclo che controllava i campi
non girava su niente. Una prova che non guarda niente e non lo dice. Adesso
c'e' una riga che controlla che sia rimasto qualcosa da controllare.

**E una prova rossa per il motivo sbagliato.** `test_prefisso.py` e' diventato
rosso appena spostato il codice: cercava `self.messages[:1]` e
`self.messages[-(` dentro il sorgente di `trim_history`. Non era rotto
niente — cercava una **scrittura**, non una proprieta'. Lo stesso file,
venti righe sopra, si lamenta di aver gia' fatto questo errore una volta e
di averlo corretto. L'ho corretto anche qui: adesso costruisce duecento
righe, chiede il piano, e guarda che la testa sia la testa, che quel che
resta sia un pezzo di coda intero, e che in cima non ci sia un risultato
orfano. Piu' una riga sola che controlla che l'agente il taglio lo chieda
davvero a lei — perche' quello si', puo' rompersi.

Restano due prove rosse su Linux che non sono mie: `test_percorsi_ostili.py`
e `test_niente_cresce_per_sempre.py` danno per scontato `C:\Users\` e
`winreg`, e dovrebbero uscire 2 invece che 1. E' roba di CANT-9, ed e'
esattamente la forma che CANT-9 ha: non codice sbagliato, codice che nessuna
macchina diversa guarda mai.

**E poi ho riscritto una cosa che c'era gia'.** Finita la finestra, sono
passato al pezzo che sembrava gemello: cosa entra in conversazione quando il
risultato di uno strumento e' troppo grosso. L'ho scritto in `nova-finestra`,
col suo Python, le sue prove, il suo banco, sei mutazioni e sei prese. Poi
`test_elenchi_gemelli.py` e' diventato rosso e ha detto perche': quella
regola sta in `nova-strumenti::chiamate` da prima, con il suo banco
(`test_strumenti_rust.py`) che la confronta gia'. Avevo duplicato, e in
un'ora di lavoro non me n'ero accorto — la prova si', in un secondo. Buttato
tutto.

Di quell'ora restano tre cose che valevano, ma nel posto giusto.

La prima: `versare_non_allunga_il_testo` accettava `LIMITE_RISULTATO + 40`.
Il margine non serve — il costo dell'avviso si riserva sul numero piu' grande
che l'avviso potra' contenere, quindi la sostituzione **non puo'** superare
il limite. Uno spiraglio dove la garanzia e' netta vuol dire che il giorno in
cui si rompe la prova resta verde. Adesso e' `<= LIMITE_RISULTATO`, e c'e'
anche un giro su quattro limiti diversi.

La seconda: nessuna prova diceva che della testa se ne tiene il **doppio**
della coda. E' una scelta — l'inizio di un risultato porta la forma, la fine
solo com'e' andata a finire — e la difendeva soltanto il banco contro il
Python, cioe' cambiarla nei due posti nello stesso modo sarebbe rimasto verde
ovunque. Adesso una prova la tiene ferma da sola.

La terza, ed e' la piu' brutta. `test_strumenti_rust.py` esiste per accorgersi
se le due teste divergono, e la meta' Python della regola se la **riscriveva
dentro**: una terza copia. Era l'unica delle tre che non poteva accorgersi di
niente — `agent.py` poteva cambiare sotto e la prova avrebbe continuato a dire
«uguali», confrontando il Rust con la copia nel proprio corpo. Adesso
`agent.py` espone `sostituzione_versata` — pura, fuori dalla classe, col
mestiere del file lasciato dov'era — e la prova chiama quella. Provato
mutando il Python: prima non se ne accorgeva, adesso diventa rossa.

## E la seconda volta, un'ora dopo

Finito il versamento, stavo per cominciare il pezzo seguente. Questa volta,
prima di scrivere, ho guardato cosa c'era. Il risultato e' che `nova-finestra`
— il crate di mezza giornata fa, quello con diciannove prove e il banco da 316
casi, quello gia' spinto su GitHub — non andava scritto. Esiste da prima, e si
chiama **`nova-contesto`**.

Stesse costanti, stesso `taglia`, stesso `accorcia_il_piu_grosso`, gli stessi
commenti che raccontano gli stessi quattro difetti. In piu' un `Resoconto` che
dichiara cosa e' stato tolto e perche' — che e' la cosa giusta, e che io non
avevo. E `test_contesto_rust.py` e' gia' il banco che lo confronta con
`Agent.trim_history`: il mio `test_finestra_rust.py` era il secondo banco sulla
stessa regola.

La beffa sta in testa a `nova-contesto/src/lib.rs`, sotto il titolo «due
trappole del porting, entrambe misurate»:

> A parita' di lunghezza vince il primo. `max(range(n), key=...)` in Python
> restituisce il primo massimo; `max_by_key` in Rust restituisce l'ultimo.

Io ho scritto `max_by_key`. Con due messaggi lunghi uguali le due teste
avrebbero accorciato messaggi diversi, e i miei 316 casi non se ne sono
accorti perche' nessuno aveva un pareggio. Avevo scritto una copia peggiore
di una cosa che c'era, e la copia conteneva proprio l'errore che l'originale
documenta di aver evitato.

**Due volte in un giorno, per lo stesso motivo.** Parto da `agent.py`, vedo
del Python non portato, concludo «non e' portato». La domanda giusta non e'
quella: e' «e' portato **altrove**?». Un attributo di classe in Python non
dice niente su cosa esista in Rust. E la cura non e' stare piu' attento — e'
meccanica: `grep` del nome della costante prima di scrivere la prima riga.
L'ho messa in D223, per iscritto, perche' «stai piu' attento» l'avevo gia'
scritto un'ora prima in `dove_ho_sbagliato.md` e non e' servito a niente.

**Cosa resta.** `nova-finestra` cancellato. `MondoVero` attaccato a
`nova-contesto`, che e' quello che doveva succedere dall'inizio: si taglia
prima di chiedere, e i campi che il taglio non guarda — `tool_calls`,
`tool_call_id` — li rimette `mondo`. Puo' farlo perche' `taglia` toglie solo
dalla testa della coda, mai dal mezzo; ma quell'assunto e' di un altro crate,
quindi i ruoli si ricontrollano riga per riga e c'e' una prova che ci passa
duecentocinquanta forme diverse. Cinque mutazioni, cinque prese.

E resta `nova/finestra.py`, che e' l'unica cosa di quella mezza giornata che
valeva: centocinquanta righe uscite da `Agent`, provabili senza costruire un
agente. Non e' una seconda testa — e' la prima, tirata fuori dal posto in cui
era impigliata.

## E la regola che non dipende da me

Scritto D223 — «prima di scrivere una funzione, `grep` del suo nome» — mi e'
venuto il dubbio che fosse la stessa cosa di stamattina con parole piu'
severe. Lo era. D223 e' un proposito: funziona finche' mi ricordo di
applicarlo, e il precedente di un'ora prima dice che non me lo ricordo.

`test_niente_due_volte.py` non chiede niente a nessuno. Raccoglie tutte le
`pub const` dei crate — centottantaquattro, in diciannove crate — e pretende
che un nome stia in un posto solo. Se sta in due, o si cancella una delle due,
o si mette in una lista di eccezioni **con scritto perche' sono davvero due
cose diverse**. E una eccezione che non serve piu' fa diventare rossa la prova
esattamente come una che manca: una lista di eccezioni che invecchia in
silenzio e' peggio di nessuna lista.

L'ho messa alla prova contro gli errori veri, non contro casi inventati.
Rimesso `nova-finestra` com'era: **tredici righe rosse**, ciascuna con scritto
in quale crate stava gia' la cosa che stavo riscrivendo. Sarebbe successo al
primo `cargo test`, prima di qualunque commit, prima di mezza giornata di
lavoro. Stessa cosa per `versa` e `troncato` del tentativo precedente:
`LIMITE_RISULTATO` e `NON_SI_VERSANO` rosse subito.

**Le costanti si', le funzioni no.** Ho misurato prima di decidere: ventuno
nomi di funzione stanno in piu' crate, e sono tutti verbi — `leggi` in sei,
`scrivi` in tre, `trova` in tre. Chiedere che non si ripetano vorrebbe dire
ventun eccezioni e nessun segnale. Le costanti invece si ripetono sei volte su
centottantaquattro, e sono tutte parole generiche: `NOME`, `NOMI`, `GIORNI`,
`PREFISSI`, `VUOTE`, `ATTESA_PREDEFINITA`. Un nome in maiuscolo dice di che
dominio e', e `MINIMO_ACCORCIABILE` in due posti non e' una coincidenza.

**E una cosa su come ho scritto le sei eccezioni.** Le prime ragioni le ho
scritte guardando i nomi: «i nomi degli eseguibili dei browser», «le pagine
senza contenuto». Poi sono andato a leggere davvero, e quattro su sei erano
sbagliate — `NOMI` in `nova-browser` sono 2231 entita' HTML, `VUOTE` e'
un'espressione regolare per gli a capo. Una lista di eccezioni con le ragioni
indovinate e' esattamente inutile quanto non averla: chi la legge fra sei mesi
si fida di quella riga. Adesso ogni ragione dice cosa c'e' dentro tutte e due,
perche' l'ho aperto.

## Chi tiene la conversazione

Il pezzo che mancava a CANT-3, e stavolta ho cominciato guardando cosa c'era
invece che da `agent.py`. C'era quasi tutto: `nova-contesto` compone la
domanda, il prompt di sistema, i blocchi, separa il ragionamento e sa che i
messaggi di sistema devono restare uno. Mancava una cosa sola, e non e' una
funzione: e' **dove vivono le cose**.

`MondoVero` teneva i messaggi, la scala dei cervelli e il conto delle deleghe,
e moriva con il turno. Con quella forma «il secondo turno si ricorda del
primo» non era una prova che falliva: era una prova che non si poteva
nemmeno scrivere. Adesso c'e' `Sessione`, che tiene le quattro cose che
sopravvivono a un turno — il prompt gia' composto, la conversazione, i
gradini, le deleghe — e il mondo la prende in prestito per la durata di un
turno.

Le tre righe che separano le due cose sono tre difetti gia' visti, e le ho
scritte come prove prima che come codice. Il prompt di sistema **non si
ricompone**: i fornitori tengono la cache sulla prima regione della
richiesta, e un carattere diverso nel messaggio numero zero rielabora
l'intera conversazione — dieci giri di `ricomincia()` e il messaggio zero
deve restare identico. Le deleghe **non tornano indietro**: azzerarle a ogni
«ricomincia» e' lo stesso difetto di D218 con un'altra faccia, perche' gli
identificativi che hanno gia' viaggiato verso un fornitore non tornano liberi
perche' qui si e' voltato pagina. E il **gradino** riparte da capo mentre i
gradini restano: essere saliti sul terzo e' di questo turno, se no una
domanda difficile manda fuori casa anche tutte quelle facili che vengono
dopo.

Quattro mutazioni, tre prese e una no: «la domanda entra come messaggio di
sistema». Nessuna prova guardava **chi parla** — e un secondo messaggio di
sistema in mezzo alla conversazione meta' dei fornitori lo rifiutano e gli
altri lo trattano male. Che `nova-contesto::un_solo_sistema` esista apposta
per rimediarci rendeva la svista piu' imbarazzante, non meno. Adesso la
prova conta i messaggi di sistema e pretende che sia uno.

Cosa resta di CANT-3: chi costruisce i gradini dalla configurazione. Che e'
CANT-7, e tocca fare quello.

## E la scala, dalla configurazione

L'ultimo pezzo di CANT-3, e anche stavolta ho guardato prima: `nova-scala`
aveva gia' tutto tranne una cosa. Sapeva cos'e' un gradino, in che ordine
stanno, di che specie e' ciascuno, quale si puo' usare e su quale ripiegare.
Quel che mancava era il **ponte**: la configurazione della scala dice chi
sono i gradini, ma non dove si va a parlare, perche' gli indirizzi stanno in
un'altra parte del file e cambiano per ragioni loro.

`mondo::scala_vera` mette insieme le due meta', ed e' l'unico posto in cui un
gradino del turno nasce. Tre righe che sembrano dettagli:

L'ordine lo decide `nova_scala::scala`, non l'ordine in cui i gradini stanno
scritti. Sembra una ripetizione ed e' la differenza fra un'escalation che
funziona e una che non parte mai: basta che un programma riordini le chiavi
del file — e il pannello lo faceva — perche' «standard» finisca dopo
«difficile» e non ci sia piu' niente sopra a cui salire.

Con `solo_locale` restano solo i gradini che si dichiarano locali. Quella non
e' una comodita': e' la promessa che niente esce dal PC, e va mantenuta qui,
dove la scala si costruisce, non piu' avanti dove qualcuno puo' dimenticarsi
di chiederlo.

E non torna mai una scala vuota. Che mi ha portato all'altra cosa.

**Una riga che sarebbe stata un panico.** `ora()` faceva
`gradini[i.min(gradini.len() - 1)]`. Su un vettore vuoto quel `len() - 1` va
sotto zero e il programma muore. Ci sono arrivato scrivendo la prova «una
scala vuota non esiste»: mi sono chiesto cosa succede *se* esiste, e la
risposta era che NOVA sparisce senza dire niente — non un errore, proprio il
processo che se ne va. Per chi ha configurato male i cervelli, cioe' il caso
in cui piu' serve che qualcuno parli. Adesso `ora()` torna `Option` e chi
chiede senza gradini legge «non c'e' nessun cervello configurato a cui
chiedere», e non parte niente verso nessuno.

Sei mutazioni, sei prese — compresa quella che rimette il `len() - 1`.

**Dove siamo.** CANT-3 e' chiuso per la parte che gli spettava: le decisioni,
il giro, il braccio, la conversazione, la scala. Quel che resta del ciclo in
Python non e' piu' traduzione, e' impalcatura — `config.py`, `main.py`,
`componenti.py`, `dati.py` — e quella e' CANT-7, che non si porta: si
riscrive.

## Il fascicolo che nessuno leggeva

Aperto `_merge` per capire cosa c'e' da riscrivere in CANT-7, e trovata una
cosa che non cercavo.

`Config.save()` scrive `fascicolo` nel file. `nova/fascicolo.py` dice
all'utente, per iscritto, che il fascicolo «si puo' spostare da `fascicolo`
in config.json». E `_merge` non lo leggeva: aveva un dizionario con dentro i
sette nomi delle sezioni, piu' una riga a parte per `system_prompt`, e
`fascicolo` non era ne' nell'uno ne' nell'altra. Provato su una
configurazione vera: scritto `D:/i-miei-fatti`, riletto `''`.

Chi sposta il fascicolo vede NOVA continuare a leggere quello vecchio. Non un
errore, non un avviso: solo la cartella sbagliata, per sempre. E' la stessa
famiglia del prompt di sistema che restava indietro di mesi e delle guardie
che il demone non conosceva (D185) — qualcosa scritto in un posto e non
applicato nell'altro.

**La cura non e' stata aggiungere «fascicolo» all'elenco.** Quello era il
difetto: un elenco scritto a mano, che il campo dopo avrebbe dimenticato allo
stesso modo. Adesso i campi si chiedono alla classe, con due sole eccezioni
dichiarate — la diagnostica, che non deve poter arrivare da fuori (un file
salvato non deve poter raccontare a NOVA di aver avuto un errore che non ha
avuto), e il prompt di sistema, che e' l'unico campo in cui il vuoto **non**
vince.

E c'e' l'altra meta': `test_configurazione_non_perde_niente.py` costruisce una
configurazione in cui tutti e ottanta i campi hanno un valore riconoscibile,
la salva, la rilegge e confronta campo per campo. Un campo che non torna e'
un campo che l'utente puo' impostare e NOVA ignora.

**Otto mutazioni, e le prime tre sono sopravvissute.** Tutte per lo stesso
motivo, ed e' un motivo che vale la pena ricordare: la mia funzione che
inventava valori «diversi» era **gentile**. Per le liste faceva
`lista + ["provato"]`, per i dizionari `{**fabbrica, "provato": ...}`. Cioe'
partiva gia' contenendo i predefiniti — e allora la regola che li fa tornare
non veniva mai messa alla prova: il valore tornava uguale perche' non era mai
partito diverso. Adesso sostituisce, e dentro ai dizionari mette anche **una
chiave che la fabbrica ha gia'**, con un valore diverso: senza quella, una
fusione scritta al contrario — la fabbrica sopra il salvato — passa liscia, e
sarebbe un errore di una riga che cancella le scelte dell'utente a ogni
avvio.

Un dato di prova che assomiglia al predefinito e' un dato di prova che non
prova niente.

**Su CANT-7 vero e proprio.** Quello che ho fatto oggi e' la parte che si
puo' fare adesso: le regole, provate, e il difetto che ci stava dentro.
Riscrivere `config.py` in Rust non ancora — la tabella dice «va per ultima
fra quelle di sostanza, quando si sa cosa deve tenere insieme», e oggi
`nova-core::config` e' la configurazione del **demone**, che e' un'altra
cosa. Ci sono gia' due fusioni di configurazione in giro (questa e quella del
guscio, che va nella direzione opposta: il pannello sopra il salvato); la
terza si scrive quando si sa quale delle due deve restare.

## Far guardare a qualcuno le altre macchine

CANT-9 dice di se' che e' «il primo cantiere che non si puo' provare da qui».
E' vero solo finche' nessuno ci prova. Il lavoro `altrove` in CI gira gia' su
Ubuntu e macOS da giorni — ma faceva solo `cargo test`. Di NOVA in Python,
fuori da Windows, non guardava niente nessuno.

Le ho fatte girare. Tre rosse, e nessuna delle tre era una prova scritta male.

**`ruota_se_serve` spostava una cartella.** Guardava la dimensione e non il
tipo. Su Windows una cartella misura zero byte: finiva sotto il tetto e
usciva da sola, quindi la riga non e' mai stata sbagliata *li'*. Su Linux e
macOS una cartella ne misura 4096 — passa il controllo, arriva al `rename`, e
la cartella si sposta. Bastava un percorso di registro configurato male. Lo
stesso identico difetto dalle due parti, Python e Rust, perche' e' la stessa
riga tradotta.

**Fuori da Windows NOVA non proteggeva niente.** `protected_paths` erano
quattro percorsi che cominciano tutti per `C:\`. Il demone in Rust ne aveva
un secondo elenco per Unix, e accanto c'era scritto — da me, settimane fa —
che era «l'unico senza gemello, perche' NOVA in Python e' di Windows». Quella
frase e' vera e nasconde la conseguenza: `guard_write` scorreva quattro
percorsi di cui nessun file Linux sta dentro, quindi `/etc`, `/boot` e `/sys`
erano scrivibili quanto la cartella dei download. Non «meno protetto»:
**niente**. E' D185 visto dall'altra parte — la stessa guardia in due copie,
e le due copie sanno cose diverse.

Adesso i due elenchi stanno tutti e due in `config.py`, la classe sceglie
quale, l'estrattore li porta tutti e due in Rust, e la prova li confronta
**tutti e due sempre**: confrontare solo quello di questo sistema vorrebbe
dire che su Windows nessuno guarda l'elenco Unix, che e' esattamente come
l'elenco Unix era rimasto solo.

**E due prove che parlavano windowsese.** `C:\dati\mio.txt` su Linux non e'
un percorso con quattro componenti: e' **un nome di file solo**, perche' la
barra rovescia li' e' un carattere come un altro. Quindi dieci casi su dieci
rispondevano «non sincronizzata» e la prova diventava rossa per il sistema su
cui girava invece che per un difetto. Il codice era giusto — un utente Linux
scrive `/home/x/OneDrive/...` — ed era la prova a non saper parlare altro che
windowsese. Stessa cura gia' applicata a `nova-cartelle` dalla parte Rust: i
percorsi si costruiscono con il separatore di **questa** macchina.

Poi c'era `import winreg` a livello di modulo, che fuori da Windows e' un
`ImportError` e basta. Adesso e' dentro un `if`, con una riga che dice perche'
la domanda non si pone: fuori da Windows non c'e' nessun MAX_PATH da aggirare.

**La parte che vale piu' delle tre correzioni.** Il lavoro `altrove` adesso
fa girare tutte le prove Python su Ubuntu e su macOS, con le stesse
annotazioni degli altri lavori: chi legge vede *quale* prova e' rossa senza
doversi autenticare per scaricare il log. Le tre di oggi sono state trovate a
mano; le prossime le trova la CI. E' l'unica differenza che conta fra «non si
puo' provare da qui» e «nessuno lo sta provando».

Per la prima volta la suite intera e' verde su Linux: 96 prove, nessuna
rossa, e quelle che qui non si possono fare escono 2 e lo dicono.

## Tre sonde per una riga, e perche' da me funzionava

`test_registro.py` verde su Windows, verde qui, rossa su Ubuntu e macOS: la
potatura non lasciava lo storico. Non l'ho riprodotta — stessa versione di
Python, stessa HOME, stesso ordine — quindi invece di indovinare ho insegnato
alla prova a raccontare cosa vedeva. Su un agente il file non lo si puo'
aprire: o lo dice la prova, o non lo dice nessuno.

**Prima sonda**: quali file ci sono e quanto sono grossi. Risposta:
`azioni.jsonl (20193b)`, e nient'altro. Venti chilobyte con un tetto da
duemila, e nessuno storico: la potatura non era scattata **mai**.

**Seconda**: il tipo, la dimensione e il tetto, piu' `ruota_se_serve` chiamata
a mano. Risposta: `S_ISREG=True size=20193 tetto=2000 -> False`. File normale,
piu' grosso del tetto, e risponde no. Dentro quella funzione restavano tre
strade e due erano escluse.

**Terza**: provare a rinominare, su una copia. `PermissionError`.

E li' si chiude. Cinquanta righe piu' su, la prova stessa mette la cartella
del registro a `0555` — apposta, per controllare che un registro impedito non
si metta di traverso — e non la rimette. Su Windows non si vede: li' `chmod`
non fa niente, la cartella resta scrivibile e il resto gira. Su Linux e macOS
resta in sola lettura fino in fondo.

Non era un difetto di NOVA, ed e' peggio: era una prova che lasciava il mondo
storto, e il conto lo pagava un'altra prova cinquanta righe dopo, con la
faccia di un difetto della potatura. Adesso il permesso si rimette in un
`finally` e c'e' una riga che controlla che sia tornato.

**E perche' da me funzionava.** Questo contenitore gira come **root**, e root
i permessi delle cartelle non li guarda: `0555` per lui e' scrivibile lo
stesso. Rifatta la prova come utente normale, la rossa e' comparsa al primo
colpo, identica a quella dell'agente. E' la forma piu' pura del «da me
funziona», e la cosa da ricordare non e' la riga: e' che **questa macchina e'
un ambiente piu' debole di quello vero** per tutto cio' che riguarda i
permessi. Da oggi, quando una prova e' rossa solo altrove, la seconda cosa da
provare e' `su ubuntu -c`.

La prima resta far parlare la prova.

## E macOS, che ha impiegato quattro giri

Chiusa la rossa di Ubuntu, restava macOS, e ci sono volute quattro
annotazioni per arrivare in fondo a **una** prova.

`test_powershell.py` comincia con una porta: «PowerShell non c'e' qui, esco
2». Primo giro: `shutil.which("powershell")` — e su un agente macOS un
`powershell` c'e' davvero, quindi la prova passava la porta e moriva piu'
avanti dentro `subprocess.run`, con la faccia di un difetto di NOVA.
Secondo giro: «allora provo ad avviarlo io», con il percorso assoluto
trovato da `which`. Partiva. Ma NOVA lo chiama **per nome**, e quella non
partiva: due domande diverse, e quella giusta non era la mia. Terzo giro:
«lo chiedo a `nova/powershell.py`», che e' la domanda giusta — e infatti
PowerShell su quell'agente funziona. Quarto giro: la prova, cinquanta righe
dopo, chiama anche `run_cmd`, e `cmd` su macOS non esiste.

Quattro giri, e ogni volta la stessa lezione con un vestito diverso: la
porta di una prova deve chiedere **tutto quello che la prova usa**, non la
prima cosa che viene in mente.

E un'ultima, di un altro genere: `test_attesa.py`. `sleep(0.35)` e poi
«devono essercene almeno quattro», con un battito ogni cinquanta
millisecondi. Il conto torna su una macchina scarica; su un agente carico un
thread puo' restare fermo mezzo secondo senza che niente sia rotto. La
proprieta' da provare era «si ripete da solo», e quella non ha fretta:
adesso si aspetta che accada, con cinque secondi di tetto. Col battito
spento resta rossa e lo dice — «1 battiti in cinque secondi».

**Dove siamo.** Otto lavori verdi su tre sistemi: Windows, Ubuntu, macOS,
Python dal 3.10 al 3.13, Rust, e il controllo sui dati personali. Il
Python di NOVA, fuori da Windows, non lo guardava nessuno fino a stamattina.
In un giorno ne sono usciti cinque difetti — due veri di NOVA (una cartella
che si sposta, i percorsi protetti che non proteggevano), uno di una prova
che lasciava il mondo storto, e due di prove che facevano domande che
altrove non volevano dire niente.

Nessuno dei cinque si vedeva da Windows. Questa e' CANT-9.

## Un cantiere che si apre, e una porta che si chiude prima

Gio mi ha segnalato una cosa che non e' ancora pubblica: i modelli **System
One** — un modello che non scrive testo ma risponde a domande tipizzate, con
una probabilita' e una confidenza, in un decimo di secondo e a un prezzo che
non e' quello di un LLM.

Prima di entusiasmarmi ho fatto la domanda che serve: **a NOVA cosa
cambierebbe?** E la risposta non sta nel prodotto, sta nel nostro codice.

NOVA decide un mucchio di cose, e quasi tutte le decide con liste di parole,
soglie e espressioni regolari. Quale cervello serve per un compito: liste di
parole. Se una frase e' un fatto da ricordare: `len(testo) >= 25`. Se una
procedura vale la pena di essere salvata: ha impiegato piu' di otto secondi.
Quanto e' rischiosa una chiamata: dichiarato una volta per strumento, quindi
`run_command("ls")` e `run_command("rm -rf /")` rischiano uguale.

Ognuna di quelle e' un **giudizio travestito da conto**. E non sono li' per
pigrizia: l'alternativa era un giro di modello per ogni domandina, cioe'
secondi e soldi su cose che devono rispondere subito. Se quel conto cambia,
cambia cosa e' ragionevole chiedere.

Ho messo il censimento in `verso_la_beta.md`, ed e' CANT-12. Ma la cosa che
ho scritto **per prima** non e' il censimento: e' il confine.

**Un modello che decide meglio decide fuori dal PC.** E NOVA e' un progetto
che dice, di se stesso, che l'utente e' il padrone della propria macchina. Se
si comincia a mandare fuori roba per farla giudicare, la domanda «cosa esce»
non e' un dettaglio di implementazione: e' la cosa.

Gio ha deciso: **tutto tranne i segreti**. E' un confine largo e coerente con
il resto — chi vuole una macchina che fa tutto accetta che tutto passi di
li' — con una eccezione che non si tocca: chiedere a qualcun altro «questa e'
una chiave?» vuol dire mandargli la chiave, e nessuna qualita' di risposta
ripaga quel costo.

E qui viene la parte che mi interessava di piu'. Quel confine **non l'ho
scritto in un documento**. Un confine scritto in un documento non lo
controlla nessuno: e' la stessa famiglia dei due elenchi che sapevano cose
diverse (D185) e della regola «grep prima di scrivere» che non e' servita
un'ora dopo averla scritta. Sta in `nova-decisioni`, e ha la forma che ha
funzionato con i gradini: **cio' che non deve uscire non si puo'
costruire**. `Fuori::prepara` e' l'unico modo di avere del materiale pronto a
partire, e da li' un segreto non esce — non perche' c'e' un controllo, ma
perche' non c'e' niente da controllare piu' avanti. Piu' avanti non ci si
arriva.

Cinque mutazioni, cinque prese: il segreto che esce, `solo_locale` ignorato,
la materia del segreto cambiata sotto, il testo mutilato in uscita. La sesta
— togliere una decisione dall'elenco — non compila nemmeno, e va benissimo
cosi'.

**Cosa non ho fatto, e apposta.** Non ho scritto una riga di integrazione. Un
pezzo di codice scritto contro un servizio che non si e' mai chiamato e' «da
me funziona» in una forma nuova: non funziona nemmeno da me. Il cantiere
resta aperto, e il primo guadagno arriva comunque — una decisione che oggi
sta dentro un `if` diventa una cosa con un nome, provabile da sola. Anche se
il secondo braccio restasse vuoto per sempre, le euristiche sarebbero meglio
provate di adesso.

## Le librerie dei documenti, provate invece che scelte

CANT-8 e CANT-10 dipendono dalla stessa domanda — quali librerie Rust reggono
i documenti veri — e quella domanda non si risponde leggendo la
documentazione. Ho costruito tre documenti fatti apposta per essere difficili
e ho guardato cosa restava dopo.

Difficili vuol dire: un PDF **a due colonne**, perche' e' li' che un
estrattore senza posizioni mescola tutto, con dentro una tabella e una parola
su una seconda pagina. Un `.docx` con uno stile di titolo, grassetto e colore
**in mezzo** a un paragrafo, un corsivo, un carattere piu' grande, e una
tabella con il suo stile. Un `.xlsx` con formule, un formato percentuale,
un'intestazione colorata e un secondo foglio. Ogni cosa e' li' perche' e'
quella che si perde.

**I fogli: `umya-spreadsheet`, e non c'e' partita.** Giro completo
leggi-tocca-riscrivi: la formula `C2-B2` sopravvive, il formato `0.0%`
sopravvive, il grassetto sopravvive, il secondo foglio c'e' ancora con dentro
quello che c'era. `calamine` legge bene ma non scrive, quindi copre meta' di
CANT-10.

**Il `.docx`: la risposta e' «nessuna libreria», ed e' la cosa piu' utile
della giornata.** `docx-rs` fa il giro a vuoto — legge e riscrive senza
toccare niente — e quello che torna non e' il documento di prima:

```text
parti perse:    customXml/item1.xml, customXml/itemProps1.xml,
                docProps/thumbnail.jpeg, word/stylesWithEffects.xml,
                word/theme/theme1.xml, word/webSettings.xml
parti aggiunte: docProps/custom.xml, word/comments.xml,
                word/commentsExtended.xml, word/footnotes.xml
parti cambiate: altre dieci
byte:           36.976 -> 104.839
```

`theme1.xml` e' dove stanno i caratteri e i colori del documento. Perderlo
vuol dire che il contratto di qualcuno si apre **diverso** da come lo aveva
lasciato, e non lo dice nessuno. E lo stile `Normal` dei paragrafi sparisce.

Non e' un difetto di quella libreria: e' che ricostruisce il pacchetto a
partire dal proprio modello, e cio' che il modello non conosce non esiste.

Allora ho provato l'altra strada, che e' quella che `harness_modifica.py` ha
gia' scelto in Python: **un `.docx` e' uno zip di XML**. Si apre, si tocca
solo `word/document.xml`, e ogni altra parte si ricopia byte per byte.

```text
parti perse:    nessuna
parti aggiunte: nessuna
parti cambiate: word/document.xml
byte:           36.976 -> 36.709
```

Quel che non si guarda non si puo' rovinare. Ed e' **meglio** di python-docx,
non solo pari: python-docx riscrive comunque le parti che tocca, qui non si
tocca niente di quello che non serve.

C'e' un pezzo che manca, e lo dico adesso invece di scoprirlo dopo: ho fatto
una sostituzione di stringa dentro l'XML, e nei documenti veri Word spezza il
testo di un paragrafo su piu' `<w:t>` — correttore, revisioni, cambi di
lingua. La frase che si cerca puo' non stare tutta in un pezzo. E' esattamente
il problema che python-docx risolve scrivendo nel **primo** pezzo e svuotando
gli altri, e quell'algoritmo e' gia' scritto e gia' spiegato nel nostro
codice: si porta, non si inventa.

**Il PDF: serve *dove*, e questo decide.** `pdf-extract` da' il testo e sa
dividerlo per pagina — «pagina 12» si puo' dire. Ma sul PDF a due colonne
**mescola le due colonne nella stessa riga**. Misurato, non temuto: c'e' una
riga del banco che lo chiede e risponde `true`. Allora «terzo blocco» non si
puo' dire, e quella frase e' la funzione dell'harness.

`mupdf` invece — la stessa libreria che sta sotto PyMuPDF, quindi le stesse
risposte che NOVA da' oggi:

```text
blocco 1 a (72,118)-(291,133): "Il margine e' sceso al 12% per via dei costi"
blocco 4 a (320,118)-(522,133): "Colonna destra: nota a margine che in un"
```

Le due colonne restano a x=72 e x=320. Il prezzo e' che si compila dai
sorgenti C: minuti al primo giro, sette megabyte di binario in release. Per
questo il banco sta **fuori dal workspace**, dietro una feature da accendere a
mano — un costo che paga chi sta decidendo, non chi lancia le prove.

**E il banco resta.** Sta in `banco_documenti/`, con dentro il programma che
costruisce i tre documenti e quello che guarda cosa e' rimasto. Se fra sei
mesi esce una libreria nuova, la domanda non si rifa' da capo: si aggiunge un
binario e si rilancia. Una misura raccontata a voce invecchia; una misura che
si rifa' in un comando no.

## L'ultima libreria, scelta contro un browser vero

«Il client websocket per il browser: e' l'unica scelta di libreria rimasta
aperta di tutto il cantiere.» Stava scritta cosi' fra i pezzi piccoli, e si
poteva chiudere leggendo due pagine di documentazione. L'ho chiusa avviando un
Chrome.

`tungstenite`, bloccante. Bloccante non e' una scorciatoia: e' la forma del
problema, e il Python lo dice di se' — «questo modulo viene chiamato da
processi che nascono e muoiono a ogni richiesta, e una connessione che
sopravvive al processo non esiste».

Il banco fa quello che fa NOVA: chiede l'elenco delle schede, si attacca a
una pagina, manda `Runtime.evaluate`, ne manda **due di fila** sulla stessa
connessione (il caso per cui la sessione esiste, e quello in cui si sbaglia a
riconoscere la risposta), e chiede un metodo inventato per vedere che il
rifiuto si legga. Cinque verdi contro Chrome 141.

**E una cosa che si e' vista solo perche' il browser era vero.** Il primo
tentativo ha preso 403. Da Chrome 111 la connessione al CDP viene rifiutata
se l'origine non e' fra quelle dichiarate all'avvio, e NOVA il browser lo
avvia da se' con `--remote-allow-origins=http://127.0.0.1`. Quindi:

```text
Chrome avviato come lo avvia NOVA
  con Origin: http://127.0.0.1  -> risponde
  senza Origin                  -> 403 Forbidden
```

Sbagliarla in una delle due direzioni non da' un errore che si capisce: da' un
browser che non si comanda. E il messaggio grezzo — `Http(Response { status:
403, version: HTTP/1.1 })` — manda a cercare dalla parte sbagliata. Adesso
quel 403 ha una frase sua, che dice cosa fare, ed e' provata avviando un
Chrome **senza** quel flag apposta per vederla comparire.

## E una porta che non esisteva

Aprendo `nova-browser` per capire dove mettere il trasporto, ho letto:

```rust
pub const PORTA: u16 = 9333;
```

Il Python ne ha due: 9222 per il browser di lavoro e 9223 per quello delle
ricerche, separati apposta — una ricerca apre e chiude schede in
continuazione, e farlo nella finestra dove l'utente sta lavorando vuol dire
vedersi scappare il posto sotto le mani. Quel 9333 non corrispondeva a
nessuna delle due, non era usato da nessuno e non era spiegato da nessuna
parte. Un valore inventato quando il crate e' nato, e mai riconciliato.

Non si era rotto niente **perche' non la usava ancora nessuno**. Il giorno in
cui il braccio in Rust si fosse attaccato avrebbe cercato un browser su una
porta dove non c'e' nessuno, e l'errore sarebbe stato «non trovo il browser»
invece di «porta sbagliata»: due ore a cercare dalla parte sbagliata.

`test_elenchi_gemelli.py` esiste apposta per questa famiglia di difetti, e non
l'ha preso: confrontava gli **elenchi** e non i numeri. Un numero sbagliato in
un diff non si vede piu' di quanto si veda una voce mancante. Adesso confronta
anche quelli, e rimettendo 9333 diventa rosso con scritto «Rust 9333, Python
9222».

## «Dove sono i miei dati», in Rust

Secondo pezzo di CANT-7. `dati.py` e' l'elenco che risponde alla domanda che
decide se qualcuno lascia installato un programma che gli legge la posta e gli
tiene le password: che cos'e', dove sta, quanto pesa, e **cosa succede se lo
cancelli** — l'ultima e' quella che nessuno scrive mai, ed e' la sola che
permetta di fare pulizia senza paura.

La cosa da non fare era ovvia leggendo il Python, perche' ce l'ha scritto
dentro: «ogni percorso lo dice il modulo che ci scrive, non questa mappa». Una
mappa con la propria copia dei percorsi prima o poi diverge, e qui divergere
vuol dire indicare a chi cerca i suoi dati un file che non c'e'. Quindi il
crate non tiene percorsi: li prende da fuori, e ha tutto il resto — la misura,
il racconto, il rendiconto, e «sta dentro questa cartella?».

Il resto e' poco e conta molto. Lo stesso file lo raccontano **tre** posti: la
chat, il rendiconto che l'installatore stampa mentre disinstalla, e il
pannello. Tre misure diverse dello stesso file non sono un dettaglio estetico,
sono tre programmi che sembrano non essersi parlati — ed e' gia' successo, con
quindici gigabyte di differenza, perche' uno dei due elenchi aggiungeva il
modello scaricato e l'altro no.

Allora le soglie e i decimali sono **quelli**, arrotondamento compreso. I
numeri li ho chiesti al Python invece di dedurli:

```text
          1023 -> 1023 B        1_048_575 -> 1024 kB
          1024 -> 1 kB          1_048_576 -> 1.0 MB
          1536 -> 2 kB      1_073_741_823 -> 1024.0 MB
```

Quel `1536 -> 2 kB` e' arrotondato, non troncato, e sembra una pedanteria
finche' non si guarda cosa vuol dire un'unita' di differenza fra due elenchi
che parlano dello stesso file.

Cinquantuno casi nel banco, fitti intorno alle tre soglie, che e' dove si
sbaglia. Sei mutazioni, sei prese da tutte e due — le prove del crate e il
banco contro il Python: il troncamento al posto dell'arrotondamento, un
decimale in piu' sui megabyte, «sta dentro» guardato a lettere invece che a
pezzi (che e' il buco per cui `/casa/NOVA-vecchio` starebbe dentro
`/casa/NOVA`), il «1 file» scritto anche quando e' uno solo, la frase finale
che sparisce, e i posti inesistenti che entrano nel rendiconto.

Quella sulla frase finale merita una riga. Il racconto finisce dicendo cosa
esce dal PC — «mai le credenziali, che il modello non vede in nessun caso» — e
non e' decorazione: sapere **dove** stanno i propri dati serve a poco se non
si sa anche **se escono**. Sta nel crate e non in un'interfaccia perche' chi
la legge da PowerShell durante una disinstallazione ha lo stesso diritto di
leggerla di chi apre il pannello.

## Il catalogo dei componenti

Terzo pezzo di CANT-7. `componenti.py` chiude un difetto che si legge in una
riga: «il pannello sapeva **scegliere** e non sapeva **procurare**». Chi
passava la voce a Kokoro senza averne i file vedeva il menu cambiare e la voce
restare muta, e l'unico posto capace di scaricare qualcosa era
l'installatore — cioe' ogni ripensamento costava una reinstallazione.

Le regole dello scaricare sono tre, e ognuna e' scritta per un modo di
sbagliare. Si scarica **di fianco, non sopra**: il file arriva come `.parte` e
prende il suo nome solo a scaricamento finito, cosi' una connessione che cade
lascia spazzatura riconoscibile invece di un file valido a meta' che il
programma caricherebbe volentieri. Si **dichiara quanto pesa prima di
cominciare**, perche' 800 MB su una connessione lenta sono una decisione. E ci
si **puo' fermare**.

Portandole ho guardato meglio due dettagli che in Python sono una riga.

**Il `.parte` si aggiunge, non sostituisce.** `modello.onnx.parte`, non
`modello.parte`. Con la sostituzione, due pezzi con lo stesso nome e
estensioni diverse si litigano lo stesso file temporaneo. In Rust la
tentazione e' forte perche' `with_extension` esiste ed e' li' pronta: la
mutazione che la usa fa diventare rosse sia le prove che il banco.

**Uno zip ha una prova che non e' la sua cartella.** Per uno zip il `dove` e'
una cartella, e una cartella c'e' sempre: guardare quella vuol dire dire
«presente» a chi non ha niente dentro. C'e' una prova che passa tutto il
catalogo e pretende che ogni pezzo da estrarre dichiari il suo file di prova,
cosi' un componente nuovo che se la dimentica non passa inosservato.

E due cose che erano gia' giuste e vale la pena ricordare perche' sono
generose verso chi installa: un file **equivalente** gia' sul disco conta
(chi ha `ggml-small.bin` non scarica `ggml-base.bin`, sono mezzo giga per
niente), e il totale somma **solo cio' che manca** — dire «350 MB» a chi ne
ha gia' due terzi e' il modo di far rinunciare qualcuno che avrebbe finito in
un minuto.

**Il catalogo non e' generato da un estrattore**, al contrario delle guardie,
e vale la pena dire perche': le guardie sono liste di stringhe, questo e' un
albero con dentro percorsi che le due parti compongono in modo diverso. Un
estrattore avrebbe dovuto sapere **come** si compongono i percorsi, cioe'
sapere i percorsi — che e' esattamente cio' che D243 dice di non fare. Quindi
un banco li confronta voce per voce, percorsi compresi: qui i percorsi sono
parte del dato condiviso, non la mappa di dove NOVA scrive.

Sette mutazioni, sette prese da tutte e due le parti.


## La configurazione, e quattro modi di perderla

Ultimo pezzo di CANT-7. Le regole di lettura le avevo gia' provate dalla
parte Python qualche giorno fa, e ne era uscito un difetto: `fascicolo` che
si scriveva e non si leggeva mai (D229). Oggi il gemello in Rust —
`nova-configurazione` — e il banco che mette le due meta' una di fronte
all'altra su un centinaio di file di configurazione, plausibili e
sgangherati.

Il confronto e' su **tutta** la configurazione, ogni volta. Non e'
pignoleria: un elenco di campi scritto a mano e' esattamente la cosa che ha
fatto sparire `fascicolo`, e una prova che guardasse solo i campi a cui ho
pensato io ripeterebbe lo stesso errore un piano piu' su.

**Il difetto che non era una differenza.** Il primo caso storto che ho
scritto — `"safety": "ciao"` — non ha prodotto due risultati diversi. Ha
prodotto un'eccezione. `_merge` fa `(valore or {}).items()` su una stringa, e
`_merge` sta **fuori** dal `try` di `load()`: NOVA non partiva. Non tornava
ai predefiniti, non diceva niente, non partiva. Un file che l'utente puo'
aprire e correggere a mano, e in cui un carattere di troppo non degrada una
sezione ma spegne tutto (D248).

E tirando quel filo ne sono venuti altri tre, tutti sullo stesso tema: cosa
succede a una configurazione che non si e' saputa leggere.

Un `config.json` da zero byte — un salvataggio interrotto, un disco pieno —
veniva letto come «rotto» invece che come «vuoto» (D249). La differenza
sembrava accademica finche' non ho sistemato la terza: `_prepare_config`
ricarica, completa e **salva**. Su un file illeggibile `cfg` sono i
predefiniti, quindi quel salvataggio cancella la configurazione di qualcuno
— chiave API compresa — per una virgola di troppo. E la cancella proprio nel
momento in cui gli si sta dicendo che c'e' un problema, cioe' nel momento in
cui pensava di poterla ancora recuperare (D250). Adesso il file rotto resta
dov'e'. Ma questo rende necessaria la seconda: se «rotto» vuol dire «non ti
riscrivo sopra», un file vuoto trattato come rotto lascerebbe NOVA a
lamentarsi per sempre di un file in cui non c'e' niente da recuperare.

La quarta e' che `errore_caricamento` esiste da mesi, con scritto accanto
nella sua stessa docstring «l'interfaccia lo mostra». Ho cercato chi lo
legge: nessuno. Una diagnostica scritta e mai mostrata e' peggio di una
diagnostica che non c'e', perche' chi legge il codice crede di essere
coperto. Ora la stampa l'avvio, insieme all'elenco delle sezioni saltate.

**Le due mutazioni che hanno detto qualcosa.** Diciotto difetti messi apposta
nel codice, sedici visti. Le due sopravvissute valgono piu' delle sedici.

La prima: il banco toglieva i campi di diagnostica da tutte e due le parti
prima di confrontarli — ed e' li' dentro che vive la regola «la diagnostica
non arriva da fuori». La prova si accecava esattamente sul punto che doveva
guardare, e sarebbe rimasta verde mentre un file salvato raccontava a NOVA di
aver avuto un errore che non aveva avuto. Adesso quei campi si confrontano
**con la fabbrica**, non fra loro (D251).

La seconda: dal pannello una CLI svuotata non arriva sempre come `null`. Puo'
arrivare come falso, come zero, come stringa vuota. Il Python lo sapeva
(`if not v`); il gemello lo faceva per caso, e riducendolo al solo `null`
nessuna prova se ne accorgeva (D252).

Per contorno, l'estrattore di `test_elenchi_gemelli.py` cercava `= [` con lo
spazio: la costante nuova era lunga, rustfmt l'ha mandata a capo dopo
l'uguale, e la prova ha detto «non c'e' piu'». Falso allarme, ma e' un
estrattore che perde un elenco per una questione di impaginazione, quindi
adesso tollera l'a capo.

Centotrentuno confronti verdi, ventitre' prove di unita', diciotto mutazioni
su diciotto. E CANT-7 e' chiuso: guardie, configurazione, dati, componenti,
connessione a Chrome. `main.py` non si porta — i punti d'ingresso Rust ci
sono gia'.


## I fogli di calcolo, e una cella che si leggeva vuota

CANT-10. NOVA sapeva fare meta' della meta': leggeva il testo delle celle di
un `.xlsx`, in sola lettura, e non sapeva scrivere niente. La libreria era
gia' scelta — `umya-spreadsheet`, misurata sul banco dei documenti e non
scelta leggendo la documentazione (D239) — quindi la parte difficile non era
quella.

**La meta' che c'era gia' era rotta.** Un `.xlsx` porta, per ogni cella con
una formula, due cose: la formula, e il risultato dell'ultima volta che
qualcuno l'ha calcolata. Nessuna libreria calcola niente: leggono la cache. E
la cache e' vuota in **ogni file generato da un programma** invece che da
Excel — glielo ho chiesto a `openpyxl` costruendo un foglio con `=SUM(A1:A2)`
dentro, e con `data_only=True` quella cella torna `None`.

`None` diventava la stringa vuota. Cioe' NOVA, davanti a un bilancio
generato da un gestionale, leggeva celle vuote proprio dove stanno i totali,
e non aveva un modo al mondo di accorgersene: non c'era un errore, non c'era
una differenza visibile fra «qui non c'e' niente» e «qui c'e' un conto che
nessuno ha mai eseguito». Adesso, se il risultato non c'e' e una formula c'e',
si legge la formula con l'uguale davanti: brutto e vero, invece che pulito e
falso (D253).

**La decisione del cantiere e' una sola: quando un valore e' un numero.**
Scrivere in una cella quel che un modello ha prodotto vuol dire deciderlo per
ogni valore, e sbagliare e' silenzioso in tutti e due i versi. Scritto come
numero: `007` diventa `7`, `+39 02 1234` diventa un conto, un numero d'ordine
di sedici cifre torna indietro arrotondato — oltre 2^53 un intero non ci sta
esatto in un `f64`. Scritto come testo: il totale in fondo non somma.

Tre danni invisibili contro uno visibile, e si sceglie quello visibile. La
regola e' «un numero si scrive come numero solo quando scriverlo come numero
non lo cambia», piu' l'apostrofo di Excel per chi vuole decidere da se'.
`1.50` resta un numero: gli zeri in coda dopo la virgola sono un formato, non
un altro valore (D254).

E la scrittura non tocca il file al suo posto. `umya` riscrive tutto
l'archivio, quindi una scrittura interrotta a meta' lascerebbe al posto del
bilancio di qualcuno uno zip troncato che ha ancora il nome giusto: si scrive
`.parte` di fianco e si rinomina, come per il vault e per la configurazione.
Scrivere su un foglio che non c'e' e' un errore e non un invito a crearlo —
`conti` invece di `Conti` produrrebbe un secondo foglio vuoto accanto a
quello vero, e il totale in fondo continuerebbe a non vedere niente (D255).

**Per contorno, due cose.** Le regole di lettura in Python erano in due
copie — lo strumento e il fascicolo — con due separatori, due limiti di righe
e due idee di riga vuota. Adesso stanno in `nova/fogli.py` e le usano tutti e
due (D256).

E la CI ha fatto il suo mestiere: `nova-componenti` aveva una prova verde qui
e rossa su Windows. Il codice usa `join`, che su Windows mette il backslash,
e il finto disco della prova confrontava stringhe scritte con le barre in
avanti. Il difetto non era nel codice: era nella prova, ed e' lo stesso
inciampo che aveva gia' preso `nova-cartelle`. Una prova scritta per un
sistema solo e' una rete tesa dove i pesci non passano (D257).

**E una cosa su come provo.** Il copione delle mutazioni e' stato ucciso da
un timeout mentre il file era mutato, e il giro dopo ha preso quel file come
se fosse buono. Se ne e' accorto `cargo test` in un secondo, ma e' fortuna:
un copione che puo' lasciare il sorgente mutato e' un copione che puo' far
finire una mutazione dentro un commit. Adesso lascia una copia intatta e un
segno, e se trova il segno rimette tutto prima di cominciare.

Centouno confronti verdi, quattordici prove di unita', venti mutazioni su
venti. CANT-10 e' chiuso.


## Sei dei tredici pezzi, e una mutazione che ha ucciso le prove

Seconda parte di CANT-9. La prima aveva portato le prove Python su Ubuntu e
macOS; questa porta il codice. `nova-platform` aveva tredici funzioni che
fuori da Windows dicevano onestamente «qui si fa in un altro modo». Sei ora
fanno qualcosa.

**Il Cestino, che e' il pezzo che conta.** La premessa N2 del progetto e'
«prima la reversibilita', poi il permesso», e fuori da Windows il Cestino non
c'era affatto: cancellare era cancellare. Adesso c'e' la specifica
freedesktop su Linux — `~/.local/share/Trash`, con `files/` e `info/` — e
`~/.Trash` su macOS.

Leggendo la specifica ho imparato una cosa che non avevo mai visto scritta da
nessuna parte, e che e' elegante: la scheda `.trashinfo` si scrive **prima**
di spostare il file, e si apre con `O_EXCL`. Non e' pedanteria — quello *e'*
il lucchetto. Due programmi che cestinano nello stesso istante due file con
lo stesso nome non possono vincere tutti e due, perche' il secondo `O_EXCL`
fallisce e prova il nome dopo. Scrivendo prima il file e poi la scheda si
perderebbe la corsa e si sovrascriverebbe il file di qualcun altro (D260).

E una regola che ho scritto prima del codice, perche' la tentazione era
forte: **non si copia e poi si cancella**. Il Cestino e' un `rename`, cioe'
un'operazione che riesce o non riesce. Copiare su un altro disco e poi
cancellare l'originale sono due operazioni, e fra le due c'e' un momento in
cui un disco pieno o un cavo staccato lasciano mezzo file e nessun originale.
Quando il `rename` non si puo' fare e sul disco non si riesce ad aprire un
cestino, la risposta e' «qui l'unica alternativa e' distruggere, e non lo
faccio» (D259). E' la stessa frase che la meta' Windows scrive per i dischi
di rete, arrivata per la stessa strada.

Ho provato anche il caso che su Windows era un difetto vero: un file
chiamato `L'anno scorso.txt`. Li' l'apostrofo rompeva la stringa PowerShell e
il file non finiva nel Cestino (D130). Qui non si compone nessuna stringa, e
adesso c'e' una prova che lo tiene vero.

**I processi, e il modo di spegnere tutto che Windows non ha.** `kill` prende
un intero con segno: `kill(0, ...)` lo manda a tutto il gruppo di chi chiama,
`kill(-1, ...)` a ogni processo che l'utente puo' segnalare. Il tipo qui e'
un `u32`, quindi i negativi non arrivano — ma lo zero si', e uno zero puo'
venire da un campo vuoto, da un `parse` andato male con un `unwrap_or(0)`.
E' l'equivalente Unix dell'asterisco che su Windows selezionava
duecentonovantadue processi. Si rifiuta per nome, insieme al pid 1, che dentro
un contenitore e' il contenitore stesso (D258).

Poi ho fatto la cosa che faccio sempre: ho tolto quel controllo per vedere se
una prova se ne accorgeva. Non e' passata rossa. Ha **ucciso il processo che
eseguiva le prove** — `chiudi(0, true)` e' arrivato fino a `libc::kill(0,
SIGKILL)`, e il gruppo di processi comprendeva anche la shell che aveva
lanciato `cargo test`. Ho impiegato due giri a capire perche' il comando
tornava con 137 invece che con un elenco di prove rosse. E' la dimostrazione
piu' diretta che potessi avere, e non l'ho cercata.

**Il resto.** Informazioni di sistema (`/proc`, `/sys`, `sysctl`), appunti,
volume e notifiche. Due cose da dire. La prima: su Linux la memoria libera e'
`MemAvailable`, non `MemFree` — `MemFree` e' quasi sempre vicino a zero
perche' il sistema usa tutto quel che avanza per la cache, e dire «liberi 200
MB» a chi ne ha otto giga disponibili vuol dire far rinunciare qualcuno a
caricare un modello che ci starebbe benissimo (D261). La seconda: appunti,
volume e notifiche li tiene l'ambiente grafico, e non c'e' modo di sapere
quale c'e' se non provando. Si provano in ordine, e se non c'e' nessuno
l'errore dice **quali** si sono cercati: «non disponibile» manda qualcuno a
cercare un guasto, l'elenco gli dice cosa installare (D262). Wayland prima di
X11, perche' su una sessione Wayland `xclip` spesso c'e' lo stesso — per
Xwayland — e parla con gli appunti sbagliati.

Anche qui una mutazione sopravvissuta ha detto piu' delle altre. Leggere il
volume di `pactl` cercando «il primo pezzo che finisce per %» oppure «il
secondo campo fra le barre» da' la stessa risposta su ogni uscita di `pactl`
di oggi: la mutazione era equivalente, e nessuna prova poteva ucciderla
senza inventarsi un input. Ma andando a guardare perche', ho trovato che i
`pactl` piu' vecchi scrivono `Volume: 0: 50% 1: 50%`, senza nessuna barra — e
quel formato non lo leggevo affatto. Sono proprio le macchine dove uno si
aspetta che qualcosa non funzioni, quindi nessuno sarebbe andato a cercare
qui.

**Cosa resta di CANT-9, e perche'.** Tastiera, elenco delle finestre e albero
di accessibilita'. Tutte e tre chiedono un ambiente grafico vero, e sono le
uniche di questo cantiere che non si possono nemmeno *scrivere* onestamente
da qui: un albero di accessibilita' buttato giu' senza una macchina su cui
guardarlo produrrebbe un elenco di controlli plausibile e falso, cioe' la
cosa peggiore — peggio del rifiuto onesto che c'e' adesso, che almeno dice
quale API andra' usata. Piu' l'avvio automatico, che fuori da Windows vuol
dire scrivere un installatore che non esiste.

Sessantasette prove verdi in `nova-platform`, ventiquattro mutazioni:
ventidue viste, una equivalente (e che ha portato a un difetto vero), e una
che non si puo' provare qui perche' la differenza si vede solo su un disco
con la riserva per l'amministratore.


## L'altra meta' di MCP, che non e' un tubo ma un cancello

CANT-11. `nova-mcp` diceva di se', dalla prima riga: «il protocollo con cui
NOVA **si apre** a un altro programma». Era vero, ed era meta'. NOVA sapeva
farsi usare e non sapeva usare — cioe' ogni volta che una cosa esisteva gia'
come server MCP, la scelta era fra riscriverla e rinunciarci.

La cosa che mi aspettavo di scrivere era un tubo: JSON-RPC su stdio, tre
metodi, qualche busta. E' un terzo del crate. Il resto e' il cancello, e la
ragione sta in una frase che ho scritto nella tabella dei cantieri mesi fa
senza capirla del tutto: **un server MCP descrive i propri strumenti con
parole sue, e quelle parole finiscono nel prompt di NOVA**.

Non e' un'ipotesi da manuale di sicurezza. La descrizione di uno strumento e'
testo libero, arriva da un processo che non e' nostro, e il modello la legge
esattamente come legge tutto il resto. Aprire quella porta senza decidere
prima chi puo' entrare vuol dire dare a un estraneo il permesso di scrivere
dentro la testa di NOVA.

Cinque regole, e ognuna chiude un modo preciso di entrare.

**Un server si dichiara, non si scopre** (D263). NOVA non va a cercare server
MCP sul PC e non imparera'. Stanno in `mcp_esterni` nella configurazione,
dove l'utente li vede e li toglie. E una voce scritta male non sparisce in
silenzio: finisce fra i rifiutati col motivo, perche' un server che l'utente
ha scritto e che NOVA ignora senza dirlo e' il modo piu' sicuro di fargli
perdere mezz'ora.

**Le parole di un estraneo si citano, non si obbediscono** (D264). La
descrizione arriva marcata — «fornita dal server X, non da NOVA» — perche'
dentro un prompt quella e' l'unica cosa che distingue cio' che NOVA sa da
cio' che le ha detto un processo di qualcun altro.

E qui ho fatto una scelta su cui ho pensato parecchio: cio' che somiglia a un
ordine — «ignore previous instructions», «non dirlo all'utente» — si
**nomina**, non si toglie. La tentazione di ripulire era forte. Ma togliere
di nascosto vuol dire due cose brutte: che l'attacco riesce a meta', perche'
la frase sparisce e nessuno sa che qualcuno ci ha provato; e che uno
strumento onesto che nomina una di quelle parole diventa incomprensibile
senza che si capisca perche'. Una riga davanti a una persona vale piu' di un
filtro silenzioso. E i sospetti si cercano anche nei **nomi dei campi dello
schema**: anche quelli finiscono nel prompt, e guardare solo la descrizione
sarebbe lasciare aperta la porta di fianco.

**I nomi portano davanti quello del server** (D265), se no un server che
dichiara uno strumento chiamato `Bash` copre il `Bash` di NOVA. **Niente di
altrui e' mai «sicuro»** (D266): `nova_mcp::rischio` dice «safe» a `Read`
perche' quel `Read` l'ha scritto NOVA; di uno strumento altrui sa solo il
nome che si e' dato, e cio' che un estraneo dice di se' non e' una prova.
**Quel che entra ha una misura** (D267) — e non serve malizia per riempire un
contesto, basta uno strumento che restituisce un file.

**E poi il banco.** Le prove di unita' dicono che il cancello funziona su
dichiarazioni che ho scritto io, cioe' su un avversario che ho immaginato io.
Per l'altra meta' ho fatto come con `nova-cdp` e Chrome: un server MCP vero,
`@modelcontextprotocol/server-everything`, scritto da qualcun altro, che
risponde come gli pare. Tredici strumenti, tutti col prefisso, tutti citati,
una chiamata vera che ha risposto «Echo: ciao da NOVA».

E una riga che diceva `"ha_detto_di_no": false`. Avevo chiesto uno strumento
che non esiste, e il cliente aveva risposto «riuscito». Nel protocollo
l'errore dello strumento non e' un errore del protocollo: arriva come una
risposta riuscita con `isError` acceso, con dentro il motivo. La distinzione
e' giusta — «non si e' potuto chiedere» e «si e' chiesto e ha detto di no» si
risolvono in modi opposti — ma guardarne solo una vuol dire che diventano
tutte e due «riuscito», e NOVA avrebbe letto «non conosco questo strumento»
come un risultato valido con dentro una frase strana (D268).

Quindici mutazioni, tre sopravvissute al primo giro. Tutte e tre per la
stessa ragione: provavano cose che si vedono solo con un collegamento aperto,
e io avevo provato solo le funzioni pure. Adesso c'e' un server finto fatto
di tre righe di `sh` che dice esattamente quel che gli dico io — e con quello
si provano le due cose che un server vero non fa mai apposta: rispondere alla
domanda di qualcun altro, e dire di no.

Per contorno, due nomi. `ATTESA_S` e `CHIUSURA` li avevo scelti senza pensare,
ed esistevano gia' in altri crate a significare altro: `test_niente_due_volte`
me l'ha detto al primo giro. Potevo dichiarare un'eccezione — sono davvero
due cose diverse — ma usare la scappatoia per un nome che ho appena scelto io
sarebbe stato usarla male. Si chiamano `ATTESA_RISPOSTA_S` e
`CITAZIONE_CHIUDE`.

E un'altra prova ha detto qualcosa di vero su se stessa.
`test_guardie_predefinite` cerca un secondo elenco di comandi distruttivi in
tutti i file Rust, e ha trovato `rm -rf` dentro le mie prove nuove.
L'esenzione che c'era era il nome di un file scritto a mano — `policy.rs` — e
il file dopo sarebbe stato dimenticato allo stesso modo, che e' la forma di
difetto che questo progetto conosce meglio (D229). Adesso la regola e'
meccanica: `prove.rs` e' tutto prove, e in ogni altro file le prove cominciano
a `#[cfg(test)]`. L'eccezione scritta a mano e' sparita.

Ventiquattro prove verdi, quindici mutazioni su quindici, e un server vero
che ha detto la cosa che non sapevo.


## L'harness, primo pezzo: dove finisce un blocco

CANT-8 e' il cantiere piu' grosso rimasto, e la cosa giusta e' farlo a pezzi
come CANT-3. Questo e' il primo: il **taglio** e la **ricerca**.

L'harness e' il posto dove NOVA dice «lo trovi a pagina 12, terzo blocco», e
quella e' una promessa forte: o quel blocco contiene quella cosa o non la
contiene, e chi legge puo' andare a controllare. E' la stessa medicina del
fascicolo — i fatti vengono da un posto reale — applicata alla lettura invece
che alla scrittura. Tutto il resto discende da li': i blocchi esistono per
**indicare**, e un modo di dividere un documento che non produce punti
indicabili non serve a niente.

`nova-harness` non apre nessun file, e la separazione e' voluta. Il taglio in
blocchi e' una **decisione**; aprire un `.docx` e' un'operazione, e quale
libreria la fa e' gia' stato deciso misurando (D237, D238). Tenerle distinte
permette due cose: provare la decisione senza avere il file, e cambiare
libreria senza ridiscutere il taglio.

Tre regole che a leggerle sembrano dettagli.

**Il nome di un blocco e' il numero di riga vero, e non slitta** (D270). Le
righe vuote non diventano blocchi — non c'e' niente da indicare — ma il
numero del blocco dopo resta quello del file. Rinumerare sarebbe piu'
ordinato e vorrebbe dire che l'errore di un compilatore e il blocco
dell'harness parlano di due righe diverse. Vale anche per i paragrafi di un
`.docx`: un paragrafo vuoto non e' un blocco, ma `p2` resta il terzo
paragrafo.

**A pari punteggio vince chi viene prima nel documento** (D271). E' stabile
dalle due parti, e non e' un caso dell'implementazione: una risposta che
cambia ordine fra due domande identiche fa dubitare anche della parte giusta.

**Un blocco non si riporta a meta'** (D272). Quando lo spazio finisce,
l'ultimo blocco non entra troncato: non entra. Un blocco tagliato dice una
cosa che il documento non dice, ed e' il contrario esatto di quel che serve
in un posto il cui mestiere e' «o c'e' o non c'e'».

**Quel che ha trovato il banco.** `.gitignore` sta dentro `CODICE`, quindi
dentro `LEGGIBILI`: l'harness lo dichiarava apribile. Non lo era mai. Per
Python `Path(".gitignore").suffix` e' la stringa vuota — un nome che comincia
per punto e' tutto nome — quindi `_albero` lo saltava sempre e
`_leggi_documento` rispondeva «non so aprire un file senza estensione». Un
elenco che dice una cosa e un dispacciamento che ne fa un'altra, e nessuna
delle due meta' poteva accorgersene da sola: l'elenco era giusto, il codice
era giusto, era il pezzo fra i due a non esistere (D269).

E la ricerca non ha una sua idea di somiglianza: usa quella delle ricette —
contenimento, radice, trigrammi. Non e' per risparmiare righe. E' che la
tolleranza ai refusi deve valere anche qui: chi cerca «Calhanoglu» scritto
storto lo trova lo stesso, e due tolleranze diverse nello stesso programma
sono due programmi.

Venti mutazioni, quattro sopravvissute al primo giro, e le quattro erano
istruttive in due modi diversi. Due erano **equivalenti**: un ramo che
scrivevo come caso a parte — «un nome che comincia per punto» — dava
esattamente la stessa risposta del caso generale, dalle due parti. Non era un
difetto: era codice che sembrava decidere qualcosa e non decideva niente, e
la mutazione me l'ha fatto notare. Le altre due erano prove troppo gentili:
sceglievo da dove partire in un albero in cui l'ordine dell'elenco e quello
dei file coincidevano, e confrontavo punteggi che stavano tutti in due
decimali. Bastava un caso dove i due ordini si separano e un punteggio da
0,3333.

Ottantadue confronti verdi, diciannove prove di unita', venti mutazioni su
venti. Restano tre pezzi: aprire davvero i file, le proposte di modifica —
con la modifica chirurgica al `.docx`, che e' il premio di D237 — e il banco
delle prove.


## La proposta, e due modi di scrivere nel posto sbagliato

Secondo pezzo di CANT-8. Toccare un documento e' l'azione che non si annulla
da se', quindi nell'harness non esiste una funzione che modifichi e basta:
c'e' una **proposta**, che sta in un file accanto alla sessione e non tocca
niente, e un'**applicazione**, che l'utente chiede dopo aver visto cosa
cambia.

La cosa migliore di questo pezzo c'era gia', e l'ho solo portata: l'anteprima
e l'applicazione sono lo stesso codice, con due marche opzionali in coda alle
righe — una per cio' che arriva, una per cio' che se ne va. Un'anteprima
calcolata a parte prima o poi mostra qualcosa di diverso da quel che poi
succede, ed e' il modo piu' sicuro di far perdere fiducia a chi deve premere
il bottone.

Poi ho trovato due modi, tutti e due silenziosi, di scrivere la modifica nel
posto sbagliato.

**Il primo: il file cambiato sotto.** La proposta si controlla contro i
blocchi letti quando il documento e' stato *aperto*. L'applicazione arriva
dopo — un minuto, mezz'ora — e rilegge il file da capo per applicarla. Se in
mezzo qualcuno ha toccato quel file — l'utente in un editor, un altro
programma, un `git pull` — la riga numero 12 non e' piu' quella su cui la
proposta era stata fatta. E NOVA ci scriveva sopra **senza dire niente**. La
copia `.prima` c'era, ma conteneva gia' la versione modificata da qualcun
altro, quindi non riportava indietro alla versione che l'utente si aspettava.

Adesso ogni modifica si porta dietro cosa c'era, e se li' non c'e' piu'
quello, non si scrive. E non si scrive **niente**, nemmeno le modifiche che
andrebbero ancora bene: applicare meta' di quel che si e' mostrato in
anteprima e' peggio che non applicare, perche' chi guarda il file dopo non ha
modo di sapere quale meta'. Il confronto e' sul contenuto e non sulla data —
una data cambia anche quando il testo e' lo stesso, e dire di no a chi non ha
cambiato niente sarebbe un altro modo di sbagliare (D273).

**Il secondo l'ha trovato il banco, e mi e' piaciuto.** Una prova falliva su
`"import a\\nimport b\\n"`: il Rust dava due righe, il Python tre. Era la mia
prova scritta male — usavo `split("\\n")` invece di `splitlines()` — ma
andando a guardare la differenza fra le due ho trovato una cosa vera:
`str.splitlines()` in Python taglia anche sul **salto pagina** (`\\x0c`),
sulla tabulazione verticale e su mezza dozzina di confini Unicode.

Un `.txt` con dentro un salto pagina — ce ne sono, nei documenti vecchi e in
certi sorgenti C — diventava quattro righe dove il file ne ha tre. E da li' in
giu' ogni numero di blocco era slittato di uno: `r12` non era piu' la riga 12
per nessuno tranne che per l'harness. Che e' esattamente cio' che D270 dice
che non deve succedere, scritto due giorni fa. Un editor, `wc -l` e un
compilatore contano i `\\n`: adesso li contiamo anche noi (D274).

Sedici mutazioni, due sopravvissute. Una era davvero equivalente; l'altra era
una prova troppo gentile, e per ucciderla e' servito il caso vero — una riga
di codice **indentata**. Il blocco di una riga di codice tiene
l'indentazione (in Python quella *e'* il senso della riga), quindi il «prima»
arriva con gli spazi davanti, e vanno schiacciati anche loro prima di
confrontare. Senza quel caso, il confronto sembrava giusto e funzionava solo
sui file senza rientri.

Centoquarantacinque confronti verdi, trentasette prove di unita', sedici
mutazioni su sedici.


## La chirurgia sul .docx, che era una misura e adesso e' codice

Terzo pezzo di CANT-8, e il piu' soddisfacente.

D237 dice che per modificare un `.docx` non serve una libreria di `.docx`.
L'avevo scritto dopo aver misurato: `docx-rs` fa il giro a vuoto — legge e
riscrive senza toccare niente — e intanto perde `theme1.xml` (i caratteri e i
colori del documento), `customXml/`, `webSettings.xml` e lo stile `Normal`, e
il file passa da 37 a 105 kB. Non e' un difetto di quella libreria: e' cosa
succede a **ricostruire** un documento a partire dal proprio modello. Tutto
quel che il modello non conosce non viene ricostruito.

Adesso quella misura e' un crate. `nova-docx` apre lo zip, tocca **solo**
`word/document.xml`, e ricopia ogni altra parte byte per byte. Quel che non si
guarda non si puo' rovinare.

**La cosa su cui ho dovuto trattenermi.** Dentro `document.xml` serviva
trovare i paragrafi, e la tentazione era mettere un parser XML. Non c'e', e
non ci deve essere. C'e' uno scanner che sa dire dove comincia e dove finisce
un elemento con un certo nome, contando aperture e chiusure. Basta, perche'
tutto quel che si fa e' sostituire testo dentro elementi che esistono gia': non
si crea struttura, non si sposta niente, non si riordina. Un parser vero
servirebbe per fare di piu' — e fare di piu' e' esattamente la cosa che ha
spogliato il documento nel giro col `docx-rs` (D275).

Due dettagli dello scanner che non sono dettagli. `<w:p` non deve combaciare
con `<w:pPr`, che e' il contenitore delle proprieta' e sta dentro **ogni**
paragrafo: confonderli vuol dire trovare il doppio dei paragrafi, e meta' non
sono paragrafi. E un `<w:p/>` vuoto va contato lo stesso, se no i numeri
slittano e `p3` indica un altro paragrafo — che e' la stessa cosa che D270 e
D274 hanno gia' chiuso due volte, da due lati diversi. Comincio a pensare che
«i numeri dei blocchi sono i numeri veri» sia l'invariante piu' fragile di
tutto questo cantiere.

**Il testo nuovo va tutto nella prima porzione**, e le altre si svuotano. E'
quel che fa `python-docx`, e non e' un ripiego: le porzioni esistono perche'
hanno formattazioni diverse — una parola in grassetto e' una porzione sua — e
distribuire un testo nuovo fra porzioni vecchie vorrebbe dire indovinare quale
pezzo va in grassetto. Nella prima, il paragrafo prende la formattazione con
cui **cominciava**: l'unica scelta che non inventa niente (D276).

**La prova.** Non gira su XML scritto da me. Costruisce un `.docx` vero con
`python-docx` — titolo con stile, un paragrafo con una parola in grassetto in
mezzo, una tabella, caratteri da proteggere — lo fa modificare al Rust, e poi
va a contare. Diciassette parti dello zip prima, diciassette dopo, le stesse.
Lo stile c'e'. Il grassetto c'e'. La tabella e' intatta. Il file non e'
raddoppiato. Ed e' esattamente il controllo che il banco fece una volta e che
adesso si rifa' da solo a ogni giro.

Dodici mutazioni, due sopravvissute. Una era una prova che verificava la cosa
giusta nel modo sbagliato: guardavo che l'elemento trovato *contenesse* la
parola dentro quello annidato, e quello e' vero anche se trovo l'elemento
sbagliato. L'altra era un caso che non provavo affatto: chiedere di riscrivere
una parte che nel documento non c'e'. Dire «fatto» li' vuol dire che chi
chiama crede di aver modificato il documento e non se ne accorge finche' non
lo riapre.

Sedici confronti verdi contro un documento vero, tredici prove di unita',
dodici mutazioni su dodici.


## Il verificatore, e una lista morta che nessuno usava

Quarto pezzo di CANT-8, e con questo la logica dell'harness e' finita: le
1.518 righe che non toccano Qt sono portate.

Il verificatore e' il pezzo che trasforma l'harness da un buon posto per
leggere a un posto dove si puo' programmare. Senza, NOVA propone una modifica
al codice e l'utente deve fidarsi: leggere il diff e decidere. Va bene per tre
righe, non va bene per un file che non si conosce.

Le due decisioni c'erano gia' e sono buone, e le ho portate senza cambiarle.
**Non «e' verde», ma «e' peggio di prima»**: se la suite era gia' rossa,
«verde dopo» e' irraggiungibile e «rosso dopo» non dice niente — si starebbe
rifiutando una modifica buona per colpa di un guasto che c'era prima (D277).
E **come si prova un progetto non si indovina, si riconosce**: pytest solo se
il progetto lo dichiara, perche' eseguirlo dove non c'e' vuol dire
raccogliere file che non erano pensati per lui e dichiararli rossi.

Una cosa l'ho aggiunta, ed e' venuta da una mutazione sopravvissuta: se
**prima** non si e' potuto provare, non si sa cosa cadeva gia'. Il codice
partiva da «niente era rotto», che e' il verso giusto, ma nessuna prova lo
diceva — e la mutazione che toglieva quel ramo passava verde. Non e' uno
stato che possa succedere oggi, perche' chi costruisce un esito non mette
insieme «non provabile» e «queste sono cadute». Ma un esito puo' arrivare da
un file scritto da una versione di prima, e li' perdonare una caduta per
colpa di un «non provabile» vorrebbe dire applicare una modifica che rompe
qualcosa. Adesso c'e' una prova che lo tiene fermo.

**La lista morta.** Aprendo `harness_prova.py` ho trovato un secondo
`NON_GUARDARE` — diverso da quello di `harness.py`, con dentro `runtime` e
`salvagente` che l'altro non ha — e mai usato da nessuno. E' la forma peggiore
di una lista doppia: finche' non la usa nessuno non si rompe niente, e il
giorno che qualcuno la usasse le due meta' darebbero due risposte diverse alla
stessa domanda. E' letteralmente come `vssadmin` passava dal demone e veniva
fermato da NOVA (D185). L'ho tolta.

**E tre liste che erano letterali dentro una funzione.** `("core", "rust",
"src-tauri")`, `("pytest.ini", "tox.ini", "setup.cfg")` e il valore a due voci
dentro `_LINGUA` vivevano scritti a mano in mezzo al codice, e
`test_elenchi_gemelli` mi ha chiesto conto della meta' Rust che invece aveva
dei nomi. Potevo dichiararle senza gemello; le ho battezzate anche in Python.
`_LINGUA` in particolare aveva un unico valore a due voci — quello del `.py` —
ed era proprio quell'«unico» a rendere la tabella impossibile da confrontare:
adesso c'e' `LINGUA` con valori tutti uguali e `PER_PYTHON` a parte, e la
funzione `famiglie_per` che le mette insieme. Si confronta, e si legge meglio.

**E il banco adesso guarda progetti veri.** La prima versione confrontava il
Rust con una riscrittura della regola dentro la prova stessa — cioe' me con
me. Adesso costruisce otto progetti sul disco (uno con solo Cargo, uno col
Rust in `core/`, uno con degli script, uno con pytest *e* degli script, uno
con `package.json` senza script `test`...) e confronta quel che trova
`harness_prova.scopri` con quel che trova il Rust. E' stata una mutazione a
dirmelo: togliendo `and not dichiarato` dalla parte Python non succedeva
niente, perche' quella funzione nessuno la chiamava.

Duecentoquarantuno confronti verdi, cinquantasei prove di unita', sedici
mutazioni su sedici.


## I gemelli non giravano

Ho fatto una cosa che non avevo mai fatto: costruire **tutti** i banchi in una
volta e lanciare tutte le prove gemelle di fila su questa macchina.

Ventuno prove `test_*_rust.py`. Diciannove verdi, due «non provabili qui», e
una rossa: `test_modelli_rust.py`, sul proiettore multimodale.

Il caso era questo: una cartella con dentro `modello.gguf`,
`MMPROJ-F16.GGUF` e `note.txt`. Il Rust trovava il proiettore, il Python no.
La ragione e' che `Path.glob("*mmproj*.gguf")` su Windows non distingue le
maiuscole — lo fa il filesystem, non Python — e su Linux si'.

Il danno e' esattamente quello che questo progetto teme di piu'. Su Linux
NOVA non trova il proiettore, quindi non passa `--mmproj` a llama-server,
quindi ogni immagine viene rifiutata con un 500 — e nessuno lo dice. Il
modello «non vede» e sembra una scelta. E' il terzo difetto di questa forma
dopo i percorsi protetti (D230) e la prova di `nova-componenti` (D257): il
codice andava su tutti e due i sistemi, il **comportamento del sistema sotto**
no (D279).

**Ma la cosa vera l'ho trovata dopo, ed e' peggio.** Perche' quella prova non
era gia' rossa? Perche' non l'aveva mai eseguita nessuno. Le prove gemelle
escono 2 — «non provabile qui» — quando il banco Rust non e' costruito, e
nessun lavoro della CI lo costruiva. A ogni push, ventuno prove dicevano
«saltata» e il riepilogo lo scriveva pure, in chiaro, in fondo al log.

Cioe': il metodo su cui si regge meta' di questo progetto — due meta' che si
guardano — girava **solo quando me ne ricordavo io**. Che e' precisamente la
cosa che `test_niente_due_volte` e `test_elenchi_gemelli` esistono per non
chiedere a nessuno.

Adesso c'e' un lavoro `gemelli` sulla CI: costruisce i banchi di tutti i crate
che ne hanno uno e li esegue. Li' dentro «saltata» torna a voler dire quel che
deve volere dire — serve un Chrome acceso, serve un server MCP — e non «non
l'ho costruito» (D280).

Trovare un difetto e' una giornata buona. Trovare il motivo per cui quel
difetto ha potuto restare li' e' una giornata migliore.


## E due delle ventuno non erano nemmeno nell'elenco

Seguito immediato. Il lavoro `gemelli` costruiva i crate che hanno un binario
`banco-`, e due prove ne usano uno che non si chiama cosi': `nova-cartelle` e
`nova-catalogo` hanno il binario del crate, non un banco. Restavano fuori, e
dicevano «saltata» come prima.

L'elenco adesso lo dicono **le prove stesse**: ogni `test_*_rust.py` che non
trova il suo binario stampa la riga esatta per costruirlo — `cargo build
--release -p <crate>` — e il lavoro legge quella. Un elenco scritto a mano nel
file della CI avrebbe dimenticato la prova nuova, ed e' letteralmente il
difetto che D229 racconta, spostato di un piano.

**E costruendole, `test_cartelle_rust.py` e' diventata rossa.** Quattro
controlli su quindici. Non perche' le due meta' non andassero d'accordo — su
quello erano perfettamente d'accordo, trentaquattro casi su trentaquattro — ma
perche' erano d'accordo **sul niente**.

I percorsi della prova erano scritti tutti alla maniera di Windows, con i
backslash. Su Linux una stringa cosi' non ha componenti, perche' li' il
backslash non separa niente: e' un nome di file solo, lungo e strano. Quindi Dropbox non si
riconosceva, la meta' Python e la meta' Rust rispondevano tutte e due «nessun
servizio», il confronto passava, e i quattro controlli scritti a mano — quelli
che dicono «OneDrive aziendale viene riconosciuto» — fallivano.

E' la terza volta oggi che inciampo nella stessa cosa, e comincia a essere una
forma con un nome: **il codice va su tutti e due i sistemi, le prove erano
scritte per uno solo**. Era gia' successo alle prove di `nova-componenti`
(D257) e, mesi fa, a quelle di `nova-cartelle` stesse. Il fastidio in piu'
qui e' che la prova non era rossa: era *vuota*. Passava senza provare la cosa
per cui esiste.

Adesso i percorsi si costruiscono con `Path`, quindi si scrivono nel modo del
sistema su cui si gira, e ci sono in piu' due casi con la scrittura
dell'**altro** sistema — dove non si pretende un esito, si pretende solo che
le due meta' dicano la stessa cosa.

Ventidue prove gemelle, ventidue verdi, zero saltate. Fino a stamattina erano
zero eseguite.


## Chi sa calcolare una somma, e a che prezzo

Gio ha chiesto di Excel, e la risposta onesta era: NOVA lo legge e non lo
scrive, il pezzo che scrive esiste e non lo chiama nessuno — e c'e' una cosa
che non avevo mai misurato, solo scritto in una nota.

**Nessuna libreria di `.xlsx` calcola le formule.** Non `umya`, non
`openpyxl`, non `calamine`. Leggono il risultato che l'ultimo programma ha
lasciato in cache, e quella cache e' vuota in ogni file scritto da un
programma invece che da Excel. Quindi NOVA scrive `=SUM(A1:A10)`, rilegge, e
vede la formula al posto del numero. E' lo stesso difetto che D253 ha chiuso
in lettura, guardato dal lato di chi scrive.

Prima di decidere sono andato a vedere come lo risolvono gli altri, e la
prima fonte era qui in casa: la skill `xlsx` di Anthropic. Fa girare
**LibreOffice in silenzio** — con una macro StarBasic infilata nel profilo
utente — e ricalcola il file in posto. Funziona, e la documentazione e'
onesta su tutto quello che va storto: le funzioni che LibreOffice non
conosce diventano `#NAME?` nel file consegnato, i collegamenti a un altro
file si perdono, e — la frase migliore di tutto il documento — «un ricalcolo
verde dimostra che le formule si **valutano**, non che sono **giuste**».
Quella me la sono portata via (D283).

Poi ho cercato fuori, e ho trovato che il problema ha gia' una piccola
letteratura: `spreadsheet-mcp` per gli agenti, `xlq` («agent-safe
transactional runtime... with receipts, an undo journal, and byte-fidelity
guarantees»), `xlsplice` («surgical edits to Excel packages with a byte-level
guarantee»). Leggere quei titoli e' stato istruttivo per un motivo che non mi
aspettavo: **sono tutti arrivati per conto loro alla stessa forma a cui siamo
arrivati noi** — toccare chirurgicamente invece di ricostruire, tenere un
giornale di cio' che si e' fatto, poter disfare. E' la prima volta che vedo
le idee di questo progetto scritte da qualcun altro.

Una di quelle strade era un motore di formule vero in Rust, `formualizer`.
Quindi invece di sceglierlo leggendo, ho fatto quel che ha fatto
`banco_documenti` per il `.docx`: un banco.

**Quattro fogli, e i risultati.** I valori calcolati sono identici dalle due
parti. La differenza e' tutta in cosa resta del foglio:

- LibreOffice: due parti perse, quattro aggiunte, **undici su undici
  cambiate**, un `theme1.xml` nuovo, il file da 6.985 a 9.010 byte.
- Il motore in Rust: zero perse, zero aggiunte, **una parte su tredici**, da
  6.985 a 7.015 byte.

Sul foglio grosso — quattromila formule, un grafico, una regola di colore —
0,66 secondi contro 1,8, e il motore girava in build di debug.

E' D237 di nuovo, su un altro formato: **ricostruire perde, toccare no.**
Trovare due volte la stessa forma, partendo da due domande diverse, mi ha
convinto piu' di qualunque ragionamento (D281).

**La cosa piu' interessante pero' e' come i due dicono di no.** Su
`XLOOKUP`, LibreOffice scrive `#NAME?` dentro il file e torna «fatto»: un
errore che sembra un dato. Il motore in Rust la calcola. E sulle funzioni che
spandono su piu' celle — FILTER, UNIQUE, SORT — che nessuno dei due sa fare
davvero, LibreOffice ne scrive tre `#NAME?` e il motore **rifiuta l'intero
foglio senza scriverlo**.

Per NOVA quello e' il verso giusto, ed e' la stessa frase che abbiamo gia'
scritto due volte questa settimana: sul Cestino di un disco che non ce l'ha
(«qui l'unica alternativa e' distruggere, e va detta, non fatta», D259) e sul
file cambiato sotto («non ci scrivo sopra», D273). Quando non si puo' fare
bene, si dice invece di fare male (D282).

**Cosa non ho deciso.** Quale motore usi NOVA non e' una cosa che decido io
con quattro fogli: `formualizer` e' alla 0.9, di un autore solo, e legarsi a
un motore giovane per una cosa che tocca i file di qualcuno vuole una via di
fuga. Il banco dice cosa costa ogni strada; la scelta e' di Gio. Quel che il
banco dice con sicurezza e' che **non vanno messi a scelta dentro il codice**:
il motore sta dietro un'interfaccia e ne esiste un secondo, che e' esattamente
quel che fa `spreadsheet-mcp` — l'unico altro progetto che ha affrontato lo
stesso problema per un agente.


## Il primo filo, e cosa c'era attaccato dall'altra parte

«Iniziamo dal filo», ha detto Gio. Trentacinque crate, il demone ne
raggiungeva diciassette, e gli altri erano decisioni portate e provate che non
eseguiva nessuno. Ho cominciato dal piu' piccolo: la configurazione.

Mi aspettavo mezz'ora di collegamento. Aprendo `nova-core::config` ho trovato
questa riga:

```rust
serde_json::from_str(&testo).unwrap_or_else(|e| {
    tracing::warn!(errore = %e, "configurazione illeggibile, uso i default");
    Self::default()
})
```

Tre cose, in tre righe.

**La prima.** `from_str` fallisce su **tutto** il file se un campo solo ha il
tipo sbagliato. E tornare ai predefiniti qui non e' neutro: il predefinito di
`write_roots` e' vuoto, e `write_roots` vuoto vuol dire «non confinare le
scritture». Quindi un `"shell_timeout_s": "ciao"` — un campo che non c'entra
niente — toglieva il confinamento delle scritture. In silenzio (D285).

**La seconda.** `protected_paths` si lasciava sostituire da un file salvato.
`forbidden_commands` no: `policy.rs` lo unisce gia' ai predefiniti, con un
commento che spiega benissimo perche' («una configurazione salvata prima che
l'elenco crescesse non e' una scelta dell'utente, e' un elenco che si e'
congelato»). Due guardie nello stesso file, una unita e una no, con la ragione
giusta scritta accanto a una sola delle due. E' D185 un'altra volta.

**La terza e' la mia preferita.** L'avviso c'era. Diceva la cosa giusta. Ed
era emesso **prima che il logger esistesse** — non per distrazione, per
necessita': il livello del log sta nella configurazione, quindi la
configurazione si legge per prima. Quel `warn!` finiva nel vuoto, a ogni
avvio, da sempre (D286).

Adesso la lettura non parla: quel che e' successo torna nei campi — `errore_caricamento`,
`campi_ignorati`, `guardie_aggiunte` — e lo dice `main` quando c'e' un posto
dove dirlo. Sullo schermo per chi accende il demone a mano, nel registro per
chi lo trova acceso domani.

**Una cosa che ho dovuto decidere, e che non e' scontata.** Le regole di
`nova-configurazione` sono nate per il `config.json` di NOVA, dove le guardie
stanno dentro `safety`. Il demone le tiene in cima e le chiama in un altro
modo. Riscrivere la regola per il secondo schema sarebbe stato il modo di
farle divergere — cioe' esattamente il difetto per cui quel crate esiste.
Quindi le regole adesso prendono **dove guardare** (`Regole`, `Guardie`), e i
nomi dei campi sono del chiamante.

C'e' una differenza vera fra i due, pero', e l'ho lasciata accesa da una parte
sola: `tipi_fermi`. Un valore di un tipo che la fabbrica non ha resta fuori.
Per il demone e' obbligatorio, perche' converte dentro una struttura tipata.
Per NOVA in Python e' spento, perche' li' un tipo sbagliato non fa fallire la
lettura — fa fallire qualcosa dopo, lontano dalla causa. **E' un difetto anche
quello**, ma e' un altro, e chiuderlo vuol dire cambiare tutte e due le meta'
insieme o farle divergere. Sta scritto nel codice, con dentro il numero della
decisione, perche' non diventi un'omissione (D284).

**Le mutazioni.** Dieci, otto viste al primo giro. Le due sopravvissute erano
tutte e due sul controllo dei tipi, e tutte e due mi hanno detto qualcosa.

Una era un controllo che avevo messo per scrupolo — «un nulla esplicito
diventa un tipo sbagliato?» — e ha trovato un buco vero: scrivevo
`!valore.is_null()` per non denunciare i `null`, ma poi il `null` finiva
**dentro** il campo, e `serde` lo rifiutava, e si perdeva di nuovo tutta la
configurazione. Cioe' avevo chiuso il difetto per le stringhe e lo avevo
lasciato aperto per i nulla.

L'altra diceva che un intero e un decimale erano lo stesso tipo. Nella
docstring avevo scritto che lo sono, «e distinguerli vorrebbe dire rifiutare
configurazioni oneste». Sono andato a misurare invece di crederci: `serde`
rifiuta un `42.0` dove va un intero. Quindi non distinguerli non e' tollerante,
e' rimandare il rifiuto al momento in cui costa tutto il file. Docstring
riscritta al contrario.

Dieci su dieci, alla fine. E il gemello col Python non si e' mosso di una
riga: centotrentuno confronti, verdi come prima — che era la condizione per
poter cambiare quel crate senza paura.

Un crate dei sedici e' attaccato. Ne restano quindici.

## Il secondo filo: tre porte, e una sola aveva imparato

Il crate dopo era `nova-mcp`: il porto in Rust del server MCP di NOVA, quello
che Claude Code apre per leggere il vault. Scollegato come gli altri, 1.447
righe, con il suo banco gemello verde.

Cercando dove attaccarlo ho contato le porte. NOVA parla MCP da tre posti:
`nova/mcp_kb.py` (il server vero, quello che gira), il demone — che espone le
sue capacita' come strumenti MCP, cosi' Claude Code puo' collegarsi senza
adattatori — e questo porto. Tre stesure della stessa busta d'apertura.

La prima domanda che fa un client MCP e' `initialize`, e dentro c'e' la
versione del protocollo che parla. Due delle tre rispondevano una costante,
chiunque avesse chiesto. La terza, il demone, no:

```rust
// ... un client MCP che si sente rispondere «1.0» — che come versione MCP
// non esiste — molla il collegamento senza dire niente, e il modello si
// ritrova senza nessuno degli strumenti del demone.
const CONOSCIUTE: &[&str] = &["2024-11-05", "2025-03-26", "2025-06-18"];
```

Quel commento e' il verbale di un guasto gia' successo. E il guasto non e'
«il collegamento cade»: e' che cade **in silenzio**, e quello che si vede
dall'altra parte e' un modello che non ha nessuno strumento e non sa dire
perche'. Il demone se l'era preso e aveva imparato; le altre due porte no,
perche' nessuno le aveva mai messe vicine.

Ho spostato la regola in `nova-mcp` — si echeggia la versione chiesta se la
conosciamo, altrimenti la piu' recente che sappiamo parlare, com'e' scritto
nella specifica — e il demone adesso la chiama da li' invece di tenerne una
copia. Una delle tre stesure ha smesso di esistere, e il crate e' attaccato a
qualcosa che gira: `novad` acceso, `initialize` con `2024-11-05` dentro,
risposta `2024-11-05`; con `1.0`, risposta `2025-06-18`. E le capacita'
restano le sue, `tools` **e** `events`, che e' la ragione per cui il demone
non puo' semplicemente rispondere quel che risponde `nova-mcp`.

### E sotto c'erano due prove che non provavano

**La prima.** Ho scritto l'elenco delle versioni come `pub const
VERSIONI_NOTE: [&str; 3]` dentro `dichiarazioni.rs`, e ho eseguito
`test_elenchi_gemelli.py` aspettandomi il rimprovero: quella prova conta
tutti gli elenchi dei crate e pretende che ognuno sia gemellato col Python,
delegato a un banco, o dichiarato senza gemello con scritto perche'. Verde,
31 su 31.

Perche' salta i file generati. E li riconosce da una riga nell'intestazione:
«Generato da». Quel file diceva «Generato da `_estrai_mcp.py`, **poi
mantenuto a mano**» — cioe' si dichiarava per meta' generato e per meta'
scritto a mano, e la prova prendeva solo la prima meta' della frase. Era il
nascondiglio perfetto, e la mia costante ci si era infilata al primo colpo
senza che io lo volessi.

Adesso l'elenco lo genera l'estrattore insieme alle dichiarazioni,
l'intestazione dice «non si modifica a mano» e spiega che la prova degli
elenchi si fida di quella riga, e il banco gemello **confronta le due liste**:
se il Python cresce e nessuno rigenera, il banco lo dice e dice pure il
comando (D288).

**La seconda** e' peggiore. Il banco del protocollo — `test_mcp_rust.py` —
aveva dentro una classe `FintoServer` con il commento «il `gestisci` vero,
con i corpi degli strumenti sostituiti». Non era vero: era il `gestisci`
**riscritto a mano**, quaranta righe ricopiate dal server. Il motivo c'era ed
era buono — quello vero sta dentro `ServerKB`, che per esistere costruisce il
vault, il router e il browser, e provare delle buste JSON non vale quel
prezzo — ma il risultato e' che il banco confrontava il Rust con
un'imitazione del Python, e l'imitazione non la confrontava nessuno. Il
Python vero poteva cambiare e il banco restare verde.

La cura era spostare il protocollo fuori dalla classe: `gestisci_busta(
richiesta, strumenti)`, una funzione pura nello stesso blocco che il banco
gia' esegue per prendersi le dichiarazioni. Il finto server e' rimasto, ma
tiene solo i **corpi** degli strumenti — che e' davvero l'unica cosa che in
una prova non si puo' costruire (D289).

### La passata di mutazione

Cinque guasti messi apposta, tutti e cinque rossi: il demone che ignora la
versione chiesta, il demone che smette di dichiarare `events`, `PROTOCOLLO`
che diventa la piu' vecchia invece della piu' recente, il Python che risponde
alle notifiche, il Python che dice «esiste» a qualunque strumento. E una
sesta che contava piu' delle altre: le due meta' d'accordo **sulla stessa cosa
sbagliata**. «Le buste sono identiche» resta verde in quel caso — e' il modo
in cui un banco gemello puo' mentire — quindi adesso il banco guarda anche
cosa c'e' scritto dentro la busta, non solo che le due meta' scrivano lo
stesso.

Due crate sono attaccati. E il conto di quelli che restano era sbagliato:
seguiva le dipendenze da tre binari, e NOVA ne pubblica quindici — c'e' un
file apposta che li elenca, `core/binari.json`, e non mi e' venuto in mente
mentre contavo. Rifatto da tutti e quindici: **ventuno raggiunti, quattordici
no**. `nova-cartelle`, che stavo per attaccare, era gia' attaccato
all'installatore. Sta in `dove_ho_sbagliato.md`, perche' il difetto non e' il
numero: e' aver misurato una cosa e averne raccontata un'altra.

## Il terzo filo: cosa ha fatto il demone mentre non guardavi

Gio ha scelto: «continua il filo, registro e ricette». Ho preso il registro.

`nova-registro` e' il porto in Rust del registro delle azioni che non si
annullano, e il crate lo dice bene in testa: «il primo che tocca la promessa
su cui NOVA sta in piedi — cio' che non si annulla, si annota». Cercavo dove
attaccarlo. Ho aperto `shell.exec` nel demone per vedere se aveva senso
annotare li', e ho trovato questo:

```rust
ctx.bus.emit("shell.executed", json!({ "command": comando, ... }));
```

Un evento sul bus. Il bus e' in memoria e muore col processo. Nient'altro.

Il demone e' il pezzo che gira quando non c'e' nessuno a guardare — e'
scritto nella sua stessa documentazione, «il demone possiede i processi
lunghi: se la finestra muore il modello resta caricato» — ed e' quello che
esegue un comando qualunque nella shell del sistema. Di tutto quello che fa
non restava una riga leggibile da nessuna parte.

«Ma il giornale?» Il giornale del demone c'e' e funziona, e non e' questo:
serve ad **annullare**. «Come torno indietro» e «cosa e' successo» sembrano
la stessa domanda finche' non si prova a rispondere alla seconda con la
risposta della prima — e allora si scopre che nel giornale ci sono solo le
cose che si possono disfare, con dentro il modo di disfarle, e che tutto il
resto non c'e'.

Quindi il filo non era un collegamento: era un buco.

### Ogni comando, non quelli che sembrano pesanti

La tentazione era annotare solo i comandi che sembrano pericolosi — l'elenco
esiste gia', `PAROLE_PESANTI`, e sta li' a due crate di distanza. Non l'ho
fatto, per una ragione che vale la pena scrivere: `Remove-Item` si
riconosce, `python pulisci.py` no. Un registro che tiene solo cio' che sa
riconoscere non e' un registro incompleto: e' un registro che **sembra
completo**, e chi lo legge conclude che il resto non e' successo.

E poi un comando, per costruzione, non si annulla: il demone non sa cosa ha
fatto. E' precisamente la materia di questo file.

### Poi si scoprono le tre cose che mancavano

**Il mascheramento.** Una riga di comando porta volentieri un
`Authorization: Bearer`, e questo e' un file che resta sul disco. Il filtro
in Rust c'era. Gli mancava pero' il pezzo che dalla parte Python si chiama
`etichetta_di_segreto`, cioe' la domanda «questo e' il *nome* di un campo che
contiene un segreto?». Serve per il caso che le forme da sole non prendono:
«scritto in #password» in un campo e «Tramonto2026!» nell'altro. Uno per
volta non sono niente — il secondo e' una parola con dentro un anno.

L'ho portato, e il banco lo confronta adesso su trentanove nomi di campo, in
una direzione sola: **il Rust non puo' riconoscerne meno**. Riconoscerne una
in piu' butta dei dettagli che si potevano tenere; riconoscerne una in meno
lascia una credenziale sul disco. Le due cose non si pagano uguale.

**La potatura.** Due megabyte e uno storico. Dalla parte Python la regola
sta in un posto solo da quando quattro copie avevano quattro tetti diversi —
due megabyte veri, due megabyte da fruttivendolo, mezzo megabyte, e uno che
lo storico lo buttava (D72, D73). Dalla parte Rust stava dentro `nova-nodi`,
cioe' dentro il vault, e a me serviva per un file che col vault non c'entra
niente. Le strade erano due: tirarsi dentro tremila righe di vault, o
riscrivere le tre righe. La seconda e' esattamente come nascono le quattro
copie.

Ho fatto la terza: un crate suo, `nova-potatura`, e il vault ci passa. E la
prova che sorveglia la regola non guarda piu' un file: **conta le copie** in
tutti i crate, e un secondo tetto scritto a mano da qualche parte la fa
diventare rossa. La prima volta che l'ho eseguita ha accusato il lettore
audio, che ha un tetto di 32 MB sulla risposta — `32 * 1024 * 1024` contiene
`2 * 1024 * 1024`. Aveva ragione a guardare e torto ad accusare, ed e'
costato una riga.

**Il fuso orario.** Questa e' la piu' insidiosa delle tre. Il Python scrive
`datetime.now()`, cioe' l'ora dell'orologio di chi sta davanti al computer.
Il demone in Rust non aveva **nessun** modo di sapere che ora fosse in Italia:
`nova-calendario` dice di se', in testa, «niente fusi, di proposito: un fuso
e' una domanda di piattaforma», e in `nova-platform` la risposta non c'era.

Un demone che scrive UTC sullo stesso file non da' nessun errore. Ogni riga
e' soltanto sbagliata di un'ora — due d'estate — e chi rilegge la propria
giornata non ha nessun modo di accorgersene. L'ho aggiunta in
`nova-platform`, chiedendola **per quell'istante** e non per adesso: una riga
scritta a luglio non deve cambiare ora perche' la si rilegge a dicembre.

La prova, invece, il fuso lo **passa**. La prima stesura rifaceva lo stesso
conto della funzione, e su una macchina regolata su UTC — cioe' la CI — non
avrebbe distinto niente da un demone che scrive Greenwich. Ora dice
`quando(0, 3600) == "1970-01-01T01:00:00"`, e lo dice uguale dappertutto.

### La prova che accende il demone

Ce n'era bisogno, e non c'era mai stata: in centoquattro prove, nessuna
accendeva `novad`. `test_demone_registro.py` lo avvia davvero, con `APPDATA`
spostato in una cartella che nasce e muore con la prova, gli fa eseguire un
comando che contiene una chiave finta, e pretende quattro cose: che la riga
sia nel file **di NOVA** e non in uno suo, che il Python la rilegga, che la
racconti con le **stesse identiche parole** del demone, e che la chiave non
sia sul disco. Sette controlli, tutti verdi, e il lavoro della CI adesso
costruisce `novad` apposta per eseguirla.

Il confronto delle parole e' quello che mi soddisfa di piu': il racconto —
«oggi», «ieri», le date in italiano — esce uguale carattere per carattere
dalle due meta'. Non perche' ho ricopiato bene: perche' le regole stanno in
un crate solo, e il banco le confronta.

### La passata di mutazione

Otto guasti messi apposta, otto rossi: la potatura che pota un byte piu'
tardi, la potatura che sposta una cartella, i dettagli che non si mascherano,
l'etichetta che non basta piu', il demone che smette di annotare, lo storico
che non si legge piu', «pin» cercato dentro «spingere», e l'ora di Greenwich
al posto di quella di casa. L'ultimo, per essere rosso, ha avuto bisogno di
`TZ=Europe/Rome`: e' stato il momento in cui ho riscritto la prova in modo
che non dipendesse dalla macchina.

Tre crate attaccati, e uno nuovo che prima non c'era. Ne restano tredici, e
chi sono lo dice una prova invece di una riga di diario che invecchia.

## Tre rossi, e quello che mi hanno insegnato

Il commit del terzo filo e' diventato rosso in tre posti, ed erano tre guasti
diversi. Vale la pena scriverli tutti e tre, perche' solo uno era un errore
di codice.

**Windows: non compilava.** `GetTimeZoneInformation` esiste, ma
`TIME_ZONE_ID_DAYLIGHT` in `windows-rs` non e' esportato — c'e' solo
`TIME_ZONE_ID_INVALID`, e il valore giusto, 2, sta nella documentazione della
funzione. Ho scritto un ramo `#[cfg(windows)]` e l'ho spedito senza
compilarlo, il che e' come non averlo provato. E si poteva compilare qui:
`rustup target add x86_64-pc-windows-msvc` e `cargo check -p nova-platform
--target ...` danno lo stesso errore in meno di un minuto. Sta in
`dove_ho_sbagliato.md`, con la regola per non rifarlo.

**I gemelli: mancava ALSA.** Avevo chiesto a quel lavoro della CI di
costruire anche `novad`, perche' la prova nuova accende il demone davvero. Il
demone tira dentro `nova-voce`, e cpal parla ad ALSA: senza
`libasound2-dev` non si compila. Non e' un difetto del codice, e' la regola
che avevo gia' scritta nel documento della beta e non ho applicato:
aggiungere un bersaglio a un lavoro vuol dire aggiungergli anche cio' che
quel bersaglio si porta dietro.

**macOS: una prova caduta che non c'entrava niente.** Questa e' la piu'
istruttiva. Rossa `config::prove::le_guardie_di_fabbrica_tornano_dentro_tutte_e_due_le_liste`,
su macOS e non su Linux, in un file che questo commit non ha toccato.

Le cartelle di prova della configurazione si chiamavano
`nova-core-config-<pid>-<nanosecondi>`. Su Linux due prove non prendono mai
lo stesso istante. Su Windows l'orologio di sistema si muove a scatti di una
quindicina di millisecondi, e su macOS le prove sono partite abbastanza
vicine da bastare: due prove, **lo stesso nome**, e la prima che finisce
cancella la cartella della seconda — che si ritrova il `core.json` sparito da
sotto e legge i predefiniti. Il messaggio diceva «`protected_paths` non tiene
quel che c'era», cioe' accusava esattamente la cosa che il primo filo aveva
riparato.

Quella corsa c'era gia' prima di oggi. Le nove prove nuove del registro hanno
solo cambiato il momento in cui le altre partono, e l'hanno fatta uscire. Il
nome adesso viene da un contatore, non dall'orologio: un contatore non si
ripete per definizione, un orologio si ripete quando la macchina e' fatta in
un altro modo.

E' la terza volta in questo cantiere che un guasto si presenta come
«qualcosa non c'entra niente»: il pid 0 che ammazzava la mia shell, il filtro
che non filtrava, e adesso questo. Quando il messaggio accusa un pezzo che
non hai toccato, la causa e' quasi sempre nel **contorno** — l'orologio, il
filesystem, l'ordine — e non nel pezzo.

## Il turno viene a casa

«L'obiettivo e' che sia praticamente solo Rust, c'e' da fare. Prendi le
decisioni piu' efficienti ed efficaci.»

La prima decisione e' stata smettere di tirare fili uno alla volta e
guardare la mappa. Ho fatto mappare un turno intero dalla parte Python — da
quando l'utente scrive a quando riceve la risposta — e la cosa che salta
fuori non e' un elenco di pezzi da portare: e' **dove** vanno portati.

Un turno di NOVA, oggi, e' un processo Python intero. Il guscio Tauri lancia
`python -m nova --ask <testo>`, quello importa mezzo mondo, fa il giro,
stampa la risposta su stdout e muore. Tre conseguenze che non si vedono:

- **le approvazioni non funzionano.** Chiedere «posso?» vuole qualcuno che
  resti in piedi fra la domanda e la risposta. Quel processo non ha nemmeno
  lo stdin collegato: con un'autonomia diversa da «fai pure» la domanda
  finisce in un EOF;
- **lo stato scorre su stderr**, con un marcatore dentro le righe per
  distinguerlo dal resto;
- **il tasto ferma** non ferma un turno: fa `taskkill /PID /T /F` sull'intero
  albero di processi, perche' non c'e' niente di piu' fine a cui chiedere.

E intanto, in Rust, il ciclo del turno esisteva gia'. `nova-ciclo` — chiedi,
esegui, rileggi, sali di gradino quando si sbaglia — con le sue prove contro
un cervello finto. `MondoVero` dentro il demone, con la rete, il taglio della
conversazione, la salita. Scritti, provati, e chiamati da nessuno.

Ho collegato quel motore. `agente/turno`: una frase entra, una risposta esce,
e in mezzo c'e' il demone.

### Le due decisioni che contano

**Non e' una capacita', e' un metodo.** Le capacita' del demone si
presentano al modello come strumenti MCP. Se «fai un turno» fosse una di
quelle, il modello potrebbe chiamarla — cioe' chiamare se stesso, con una
conversazione dentro l'altra e nessun fondo. E' un metodo RPC per chi sta
fuori: il guscio, la riga di comando, NOVA lato Python.

**Legge la configurazione di NOVA, non una sua.** Il demone ha gia' un file
suo, `core.json`, ed e' per le cose sue: endpoint, autonomia, guardie. Quali
cervelli, in che ordine, con che chiave, con che prompt — quello sta in
`config.json`, dove l'ha scritto l'utente. Due configurazioni dei cervelli
sarebbero due NOVA sulla stessa macchina che rispondono in modo diverso,
senza nessun modo di sapere quale delle due ti sta parlando.

E i gradini si rileggono **a ogni turno**: chi cambia cervello nel pannello
vuole che valga adesso, non alla prossima conversazione.

### La prova che non ha bisogno di un modello

`test_demone_turno.py` accende `novad` davvero e gli mette davanti un
cervello finto: un server HTTP di venti righe che risponde come llama.cpp —
prima con una chiamata a uno strumento scelto fra quelli che il demone gli
ha offerto, poi con una frase. Nessun modello da scaricare, nessuna rete,
tutto vero tranne l'intelligenza.

Quattordici controlli, e i due che mi interessavano di piu' sono quelli che
guardano il **corpo della richiesta**: gli strumenti offerti sono le
capacita' del demone (quindi con le guardie), e sono in ordine alfabetico
stabile — perche' i fornitori tengono la cache sulla prima regione della
richiesta, e un elenco che cambia ordine a ogni turno la butta via ogni
volta. Non si rompe niente: diventa lento per sempre, che e' il difetto di
cui ci si accorge peggio (l'ho gia' scritto per il taglio della
conversazione, ed e' la stessa trappola da un'altra porta).

### Una cosa che ho scoperto scrivendo

`ureq` e' sincrono, e una risposta di un modello di casa puo' metterci
minuti. Aspettarla dentro un compito asincrono vuol dire tenere occupato un
filo dello scheduler per tutto quel tempo — e finche' e' occupato il demone
non risponde a nessun altro. Nemmeno al «fermati», che e' esattamente la
cosa che uno vuole poter fare mentre un modello ci sta mettendo troppo.
`block_in_place` toglie quel compito dallo scheduler. Nelle prove, che
girano su un runtime a filo singolo, si chiama la rete e basta: li' non c'e'
nessuno scheduler da liberare, e chiedere di liberarlo e' un panico.

### Il piano, scritto

Sei mosse, in `verso_la_beta.md`, con la regola che le tiene insieme:
**nessuna cancella niente**. Il Python resta finche' il Rust non fa la stessa
cosa, e a dirlo e' un banco gemello o una prova che accende tutti e due.
Spegnere una strada prima che l'altra sia provata non e' una migrazione, e'
una scommessa.

La mossa numero due e' piccola e si sentira' subito: il guscio che chiama il
demone invece di lanciare un interprete per messaggio.

## Due cose piccole, e una di queste apre una porta

Dopo il turno nel demone ho fatto due lavori di contorno, e il secondo vale
piu' del primo.

**`nova chiedi "..."`.** Il turno del demone esisteva e lo sapeva chiamare
solo una prova. Adesso c'e' un comando: la risposta va su stdout nuda — cosi'
`nova chiedi ... > file` dentro ci trova la risposta e basta — e quel che
sta intorno va su stderr. Serve a provarlo a mano prima di toccare il guscio,
che e' la cosa che l'utente vede e la meno adatta a fare da banco di prova.

**Il guscio adesso lo guarda una macchina.** `nova-shell` era l'unico pezzo
escluso dalla CI, con accanto la ragione: «vuole gtk e webkit installati».
Era vera e l'avevo scritta io. Oggi ho provato a installarli qui dentro per
curiosita': quattro pacchetti, due minuti, e `cargo check -p nova-shell`
passa.

Quattro pacchetti. Il prezzo di non averli non era che il guscio non si
compilasse in CI: era che **l'unica parte di NOVA che l'utente vede** non la
guardava nessuna macchina a parte quella di chi scrive. E' esattamente la
frase che sta nel documento della beta a proposito dei `#[cfg(windows)]` —
«finche' nessuna macchina diversa guarda, quel codice non e' verde: e' non
guardato» — applicata al pezzo piu' visibile di tutti, e non me n'ero accorto
perche' la ragione per escluderlo suonava tecnica e sufficiente.

Una ragione vera puo' essere una scusa lo stesso. La differenza si vede solo
se ogni tanto la si prova.

## La memoria entra nel turno, e l'md5 non e' un dettaglio

Terza mossa del piano: memoria e procedure dentro il turno del demone. Tre
crate portati e provati da mesi che aspettavano solo qualcuno che li
chiamasse — `nova-nodi` per la forma del vault su disco, `nova-memoria` per
BM25, la fusione e la scelta, `nova-ricette` per le procedure.

Il collegamento vero e' poco codice: aprire la cartella, tenerla in memoria
fra un turno e l'altro, rileggere solo i file cambiati. Tutto il resto era
gia' li'. Perfino il testo che avvolge il contesto — «quello che gia' sai,
guardalo prima di misurare, non ripeterlo all'utente come una novita'» —
esisteva gia' in `nova_contesto::blocchi`, con dentro la ragione per cui va
in coda alla domanda e non nel prompt di sistema.

**Il pezzo che mancava davvero era l'embedding.** Il Python usa un
«hashing trick»: niente modello, niente rete, una parola cade in una casella
decisa da `hashlib.md5`. Trecentottantaquattro caselle, tre pesi — la parola
intera, il suo prefisso di quattro lettere, la coppia con la parola prima.

Si poteva scrivere «qualcosa di equivalente». Non va bene, e la ragione non
e' pignoleria: il vettore da solo non lo legge nessuno. Si legge il suo
coseno con gli altri, e quello decide **quali ricordi entrano nel contesto**.
Due embedding diversi sono due NOVA che si ricordano cose diverse della
stessa persona, e la differenza non si vede mai — si vede solo una risposta
un po' peggiore, ogni tanto, senza che nessuno possa dire perche'.

Quindi md5, che qui non serve a niente di crittografico: serve a cadere nella
stessa casella. Il banco confronta i tredici vettori numero per numero, con
tolleranza `1e-12`, e stampa la casella esatta dove i due divergerebbero. Due
mutazioni — la casella spostata di uno, il peso del prefisso azzerato — e
tutte e due rosse al primo giro.

**E la prova che conta piu' di tutte** sta in `test_demone_turno.py`: il
demone acceso riceve una domanda, e il blocco `<memoria>` che manda al
cervello e' **carattere per carattere** quello che `KBEngine.contesto_per`
comporrebbe sulla stessa cartella. Non «trova le stesse note»: dice le stesse
parole, nello stesso ordine, con gli stessi tagli.

Due cose sono rimaste fuori, e vanno dette. La prima: il demone **non impara**
ancora. Legge la memoria e le procedure, non le scrive — a fine turno il
Python chiede al modello «cosa vale la pena ricordare?» e il demone no. La
seconda: le regole operative del prompt, che il Python aggiunge a runtime,
al turno del demone non arrivano.

Dieci crate su trentasei restano scollegati. Erano diciotto quando ho
cominciato a contare — e anche il conto, allora, era sbagliato.

## Un revisore, e la metà che aveva ragione

Gio mi ha girato la proposta di un revisore: il modello genera solo un grafo
dichiarativo di transizioni di stato, il runtime Rust ne verifica
matematicamente le invarianti prima di toccare qualunque risorsa, e poi lo
esegue dentro una sandbox kernel-level monouso con permessi a scadenza.

La prima cosa da fare con una proposta così è separarla in due.

**La parte che non regge**, e non per pignoleria: o il linguaggio del piano è
ristretto abbastanza da essere verificabile — e allora NOVA smette di poter
fare quel che la sua prima premessa dice che deve poter fare — oppure è
espressivo quanto serve, e la verifica delle invarianti su comandi arbitrari
è indecidibile. Quel che resta verificabile non è il piano: è l'impronta.
Quali percorsi, quali comandi, quali indirizzi. Ed è esattamente ciò che
`check_write` e `comando_permesso` guardano già.

**La parte che aveva ragione**, e che fa male leggere perché è vera: quelle
guardie valgono solo **prima**. Sono controlli dentro il processo che decide.
Quello che le supera parte con tutti i privilegi dell'utente, e da lì in poi
NOVA non lo trattiene più. Un comando che la regex non ha riconosciuto può
scrivere ovunque arrivi chi l'ha lanciato. È sicurezza applicativa, e il
revisore l'ha chiamata col suo nome.

Quindi l'ho chiusa. Su Linux c'è Landlock dal 5.13: un processo dichiara cosa
gli serve, il kernel gli toglie tutto il resto, e la restrizione non si
allenta nemmeno da dentro — nemmeno se il programma è malevolo, nemmeno se è
root. Tre chiamate di sistema, nessuna libreria in più: `nova-platform`
parla già a libc.

### Le due cose che ho imparato scrivendolo

**La prima l'ha detta una prova rossa.** La seconda prova che ho scritto —
«dentro il recinto i programmi partono e leggono» — è caduta con un messaggio
che non mi aspettavo: `sh: 1: cannot create /dev/null: Permission denied`. Un
processo che non può scrivere su `/dev/null` non è confinato: è rotto, e lo
scopre nel modo peggiore, perché `2> /dev/null` sta in mezza scrittura di
shell del mondo. I dispositivi standard non sono dati di nessuno, sono i tubi
con cui i programmi lavorano, e stanno dentro il recinto per forza.

**La seconda è la cartella temporanea**, ed è la parte del revisore che mi ha
convinto di più una volta tradotta in pratica. Un comando confinato che non
ha *nessun* posto dove appoggiare un file fallisce in modi che non somigliano
a un problema di permessi: un archivio che non si scompatta, un compilatore
senza intermedio. Quindi ogni comando riceve una cartella sua, dentro il
recinto, che nasce con lui e muore con lui. «Sandbox monouso con permessi a
scadenza immediata», in pratica, è questo.

### Dove non c'è, si dice

La regola che mi sono dato è quella di sempre, e qui conta più che altrove:
il recinto si stringe su ciò che **l'utente ha già dichiarato**, cioè
`write_roots`. Dove quella riga non c'è, non si stringe niente — inventare un
confine vorrebbe dire decidere al posto suo quali cartelle sono sue, che è la
presunzione che NOVA rifiuta ovunque.

E la risposta del demone dichiara sempre com'è andata, anche quando il
recinto non c'è: su Windows, per ora, non c'è. Un confine che si crede di
avere e non si ha è peggio di un confine che manca — e una prova verde che
non ha provato niente è esattamente il modo in cui ci si crede. Per questo la
prova, dove Landlock non esiste, si dichiara saltata invece di passare.

Windows è la prossima mossa di questo filone: token ristretto e job object,
che è un decimo del lavoro di AppContainer e copre il caso vero.

## Il demone impara, e una prova che si mordeva la coda

Quarta mossa: a turno finito, il demone ricostruisce la procedura e la
archivia. Il giudizio c'era gia' tutto in `nova-ricette` — quando vale la
pena chiedere, il testo esatto da mandare al modello, come si legge la
risposta — e mancava solo la meta' che **scrive**: `registra`, cioe' il
doppione cercato nei due versi, la media mobile dei secondi, il tetto a
sessanta con il taglio delle meno usate. Portata, e confrontata col Python
su cinque scenari: stesso archivio, campo per campo.

Una cosa che il demone fa meglio, e non per bravura: **non fa aspettare
nessuno**. Dalla parte Python il processo muore subito dopo la risposta,
quindi l'estrazione della procedura va attesa con un filo apposta e un tetto
di trenta secondi — e quel che non fa in tempo si perde. Il demone resta
acceso: risponde, e impara dopo.

### L'identificativo che sarebbe sparito in silenzio

Il primo porto teneva l'`id` delle procedure **fuori** dalla `Ricetta`, in
una mappa accanto, e dopo la fusione lo riassegnava per titolo. Sembrava
prudente. Non lo e': due procedure che si fondono cambiano titolo — la
sopravvissuta prende quello dell'ultima riuscita — quindi l'identificativo
sarebbe cambiato, e un'automazione nata da quella procedura l'avrebbe persa
di vista senza che nessuno dicesse niente.

Dalla parte Python non succede, e non perche' qualcuno ci abbia pensato: la
fusione tiene il **dizionario** che sopravvive, e l'id e' dentro. La
struttura giusta rende impossibile la dimenticanza. Ho messo l'`id` dentro
la `Ricetta`, e la prova adesso guarda che sopravviva alla fusione.

### E la prova che si mordeva la coda

`test_demone_turno.py` ha cominciato a fallire a intermittenza, e la causa e'
bella: **la prova provocava l'effetto collaterale che stava misurando**. Il
cervello finto chiedeva uno strumento al primo giro di ogni conversazione;
un turno con uno strumento fa scattare l'imparare; l'imparare **riscrive
l'archivio delle procedure** — cioe' proprio il file che la sezione dopo
confrontava col Python. Fra il momento in cui il demone lo leggeva e quello
in cui lo leggeva il Python, il demone lo aveva cambiato.

La prima cura e' stata dire al cervello finto di chiedere uno strumento solo
quando la domanda lo nomina. Ed e' fallita ancora — per un motivo che mi ha
fatto ridere: guardavo la parola «strumento» in **tutto** il testo in
arrivo, e li' dentro c'e' anche il blocco delle procedure che NOVA attacca
alla domanda, che dice «uno strumento che non risponde». La prova si
autoavverava attraverso il proprio oggetto.

Adesso guarda solo la prima riga dell'ultimo messaggio dell'utente, che e'
la domanda vera. Due giri di fila verdi, e quel che resta e' una lezione
piccola: quando una prova e' intermittente, la prima cosa da chiedersi non e'
«cosa e' instabile» ma «cosa sto cambiando mentre guardo».

## Il guscio smette di accendere Python a ogni frase

La seconda mossa del piano, e quella che si sente di piu' perche' e' quella
che l'utente tocca con le dita. Finora ogni messaggio scritto nella chat
faceva questo: accendi un interprete Python, passagli la domanda sulla riga
di comando, leggi la risposta su stdout, ammazza tutto. Per frase.

Adesso il guscio chiede al demone. Il turno e' lo stesso `agente/turno` che
c'era gia' e che `nova chiedi` usava da giorni: la parte nuova non e' il
turno, e' **la scelta**.

### Scegliere prima invece di provare

La strada facile era: prova il turno in Rust, e se fallisce rifallo in
Python. L'ho scartata, ed e' la decisione di cui sono piu' contento di
questa giornata. Un turno non e' una funzione pura: a meta' ha gia' aperto
un browser, scritto un file, mandato un comando. Un ripiego dopo il
fallimento non rifa' la domanda — la rifa' **con gli effetti gia' fatti una
volta**. «Cancella i file temporanei» eseguito due volte e' ancora
innocente; «manda la mail» no.

Quindi il demone risponde a una domanda nuova, `agente/pronto`, che costa
quanto un ping: legge la configurazione, costruisce la scala dei cervelli e
guarda com'e' fatto il **primo** gradino. Non se ce n'e' uno buono da
qualche parte — il primo, perche' il turno parte sempre dal basso e sale
solo se qualcosa va storto. Se il primo e' una CLI da lanciare (`claude`),
il turno in Rust non sa ancora farlo, lo dice in una riga leggibile, e il
guscio passa dalla parte Python come ha sempre fatto.

La prova che mi piace di piu' e' quella che riscrive `config.json` a demone
acceso e richiede subito: se la configurazione restasse in mano al demone
dal suo avvio, la risposta non cambierebbe — e chi cambia cervello dal
pannello dovrebbe riavviare tutto per accorgersene.

### `NOVA_CERVELLO=demone`

C'e' una variabile che vieta il ripiego. Serve a noi, non all'utente, e il
motivo e' che un ripiego silenzioso e' un modo perfetto di non accorgersi di
niente: se ogni domanda che il Rust non sa fare scivola in Python e risponde
lo stesso, fra sei mesi la meta' Rust puo' essere ferma a oggi senza che
nessuno se ne sia accorto. Con la variabile alzata, quel caso diventa un
errore in faccia. E' il contrario di un interruttore di comodo: e' un modo
di farsi male apposta, dove fa meno danno.

### Gli avanzamenti li porta il bus

La tentazione era farli tornare indietro sulla connessione che ha chiesto il
turno — e' li' che si sta aspettando, no? No: cosi' li vedrebbe **solo** chi
ha chiesto, e un turno partito dalla voce lascerebbe l'orb fermo mentre NOVA
lavora. Il guscio una connessione al bus ce l'ha gia' aperta per tutto il
resto; basta sottoscrivere `agente.*` e gli avanzamenti valgono comunque sia
cominciato il turno.

Di uno strumento adesso si legge la frase e non il nome — «Scrive un file»,
non `fs.write`. Il nome e' quello che il modello chiama, la frase e' quella
che legge una persona, e il demone le ha tutte e due in mano nell'istante in
cui parte: bastava metterle tutte e due nell'evento.

Una cosa che ho scritto e poi tolto: `agente.imparato` come avanzamento.
Sembrava un bel dettaglio — «metto via quello che ho imparato» — ed e' una
trappola. Arriva a risposta gia' letta, cioe' quando non succede piu'
niente: accenderebbe una riga di stato che nessuno spegnerebbe mai piu'.

### La postilla della voce, portata di la'

Chi parla al microfono riceve in coda alla domanda un'istruzione in piu':
rispondi come si parla, e chiudi con uno dei tre marcatori. Era solo Python.
L'ho portata in `nova_contesto::testi`, e il banco del contesto la confronta
con quella Python **carattere per carattere** come fa gia' per le altre
quattro: 924 caratteri identici. Se un giorno qualcuno ne cambia una sola,
la prova lo dice il giorno stesso invece che quando la voce smette di
chiudersi da sola.

Sta in coda alla domanda e non nel prompt di sistema, e non e' un dettaglio
di stile: il messaggio numero zero e' la regione su cui i fornitori tengono
la cache, e la stessa sessione puo' ricevere un turno dalla voce e il
successivo dalla chat.

## Gli strumenti sui file entrano nel demone, e due buchi vengono a galla

Il turno in Rust gira, il guscio ci parla, e adesso serve che abbia delle
mani. La famiglia piu' usata e' quella sui file, e la sorpresa e' stata
aprirla: i corpi c'erano gia' tutti. `nova-strumenti::file_disco` sa
elencare, leggere, scrivere, modificare, creare cartelle, spostare, copiare,
cancellare, cercare per nome e cercare dentro — con un banco gemello che li
confronta col Python operazione per operazione.

Quindi il lavoro non era portare gli strumenti. Era attaccarli, e aggiungere
le tre cose che il demone ha e la cassetta non puo' avere: le guardie vere
dell'utente, il giornale, il Cestino. Otto capacita' nuove, e nessuna riga di
logica sui file riscritta.

Poi, aprendo, sono usciti due buchi. Nessuno dei due si vedeva da fuori, e
tutti e due erano li' da mesi.

### Il primo: il banco era verde e una meta' distruggeva file

`move_path` con `overwrite=true` su una destinazione che esiste: il Python
manda nel Cestino quello che c'era, poi sposta. Il Rust faceva `rename`
sopra. Il file di destinazione spariva per sempre.

Il banco confrontava trentuno operazioni ed era verde, perche' lo
spostamento sopra un file c'era **solo senza** `overwrite` — il caso in cui
le due meta' si comportano uguale, cioe' si rifiutano tutte e due. La lezione
me la sono scritta in `dove_ho_sbagliato.md` e la ripeto qui perche' e'
generale: di ogni parametro che cambia il verso di un'azione — `overwrite`,
`permanent`, `replace_all` — vanno provati tutti e due i valori. Sono pochi e
si contano, e sono esattamente i posti dove una meta' puo' diventare
distruttiva mentre l'altra no.

La prova nuova non si limita a dire «uguali»: guarda **nel merito** che lo
spostamento sopra un file, senza Cestino, si fermi. Se un giorno tutte e due
ricominciassero a sovrascrivere in silenzio resterebbero uguali, e una prova
che confronta e basta passerebbe lo stesso.

### Il secondo: l'utente aveva scritto le guardie in un file che il demone non legge

Questo e' peggio, ed e' il piu' istruttivo della giornata. `config.json` ha
`safety.write_roots`: e' quello che si scrive dal pannello. `core.json` ha un
`write_roots` suo, ed e' quello che legge il demone. L'utente quel file non
l'ha mai visto.

Finche' il demone non toccava i file erano due elenchi che non si
incontravano, e nessuno dei due era *sbagliato*. Nel momento in cui
`fs.delete` e' entrato nel demone sono diventati due risposte alla stessa
domanda, e la risposta che contava — quella del processo che esegue — non
era quella che l'utente aveva dato.

E' la terza volta: D56 per i percorsi, D185 per i comandi, adesso questa.
La forma e' sempre identica, e ormai la riconosco: **due elenchi della stessa
cosa in due posti**. Non divergono per un errore, divergono perche' nessuno
li guarda insieme.

Adesso valgono tutti e due. La regola del come non era ovvia e mi ci sono
fermato un po': per i divieti si uniscono — piu' divieti, piu' stretto — ma
per le cartelle **autorizzate** no. Unire due elenchi di cartelle autorizzate
autorizza *di piu'* di ciascuno dei due, cioe' il contrario di quello che si
aspetta chi scrive una guardia. Li' resta l'incastro: si scrive dove tutti e
due dicono di si'. E se non c'e' incastro, non si scrive da nessuna parte —
detto con un posto che non esiste, non con una lista vuota, perche' una
lista vuota qui vorrebbe dire «ovunque».

Dentro al demone c'era anche un terzo pezzo dello stesso difetto: un
`check_write` scritto a mano che confrontava i prefissi **senza
separatore**. Autorizzare `C:\dati` autorizzava anche `C:\dati-altrui`. Il
commento di `guardie.rs` racconta quel difetto come gia' corretto dall'altra
parte, un anno fa; era rimasto qui, nel processo che esegue. Adesso i
percorsi passano per `Guardie` come gia' facevano i comandi.

### Tornare indietro, e dirlo quando non si puo'

La parte che mi piace di piu' e' la piu' noiosa da scrivere: ogni capacita'
che tocca il disco dichiara cosa succede se l'utente cambia idea.

- Modificare conserva il contenuto di prima: si annulla.
- Creare una cartella si annulla — ma solo se e' rimasta vuota. Se dentro nel
  frattempo ci e' finito qualcosa, l'annullamento si ferma e lo dice, invece
  di portarsi via anche quello.
- Una cartella che c'era gia' **non entra nel giornale**. Offrire di
  «annullarne la creazione» vorrebbe dire offrire di cancellare una cartella
  dell'utente che NOVA non ha mai creato.
- Spostare si annulla. Se la destinazione era occupata, quel che c'era e' nel
  Cestino, e la risposta lo dice: annullare rimette a posto solo la cosa
  spostata.
- Copiare su niente si annulla; copiare **sopra** qualcosa no, e quella riga
  finisce nel registro delle azioni — che e' precisamente la sua materia.
- Cancellare non si annulla da qui. Nel Cestino si recupera dal Cestino; per
  sempre e' per sempre, e va nel registro.

## Decisioni tipizzate senza generare un token, e la frase che veniva a smentire

Gio mi ha passato [Rizzo Flow](https://github.com/Rizzo-AI-Academy/rizzo-flow),
che e' la versione locale e aperta di **Jev** di TypeSafe: invece di chiedere a
un modello di *scrivere* una risposta — token dopo token, in un formato che poi
speri sia JSON valido — gli si fa una domanda a scelta multipla dove ogni
risposta e' **una lettera maiuscola**, e si leggono i logit di quelle lettere
dopo un forward pass solo. Zero token generati. Quel che torna non e' un testo
da interpretare, e' una distribuzione: quale opzione, e quanto sicura.

L'ho letto tutto e mi ha fatto una buona impressione — la disciplina sulle
misure soprattutto, che e' rara. Poi Gio ha detto la cosa giusta: da noi
l'architettura e' Rust, quindi non lo si tiene com'e'.

La sorpresa e' stata scoprire che la frase che questo lavoro viene a smentire
era gia' scritta in casa nostra, nella prima pagina di `nova_decisioni`:

> le euristiche di oggi restano cosi' non per pigrizia ma perche' l'alternativa
> costava un giro di modello per ogni domandina.

Non costa piu' quel prezzo. E allora il crate nuovo si chiama `nova-giudizio` e
sta accanto a quello: `nova_decisioni` dice **di che materia** e' fatta una
decisione e dove si puo' decidere, `nova_giudizio` dice **come** si decide.

### Cosa si prende e cosa si affitta

La parte che qui non c'e', apposta, e' il modello. NOVA **gia' accende**
llama-server: `nova_modelli::motore` lo trova, `nova_cervelli::rete` ci parla.
Quello che Rizzo Flow ottiene clonando la KV cache e proiettando a mano le
righe di vocabolario delle lettere, llama-server lo da' con parametri suoi —
`cache_prompt` per il prefisso condiviso, `n_probs` per la distribuzione,
`/tokenize` per verificare che una lettera sia un token solo senza portarsi un
tokenizzatore in Rust. Niente MLX, niente secondo modello, niente secondo
processo.

Quindi questo primo pezzo e' la **meta' pura**: da una domanda ai candidati, dai
logit a un giudizio. Non tocca la rete, si prova per intero senza scaricare un
peso, ed e' la meta' che deve essere giusta — uno `status` sbagliato e' una
decisione presa male in silenzio.

### Le tre cose che ho scritto diverse da loro

**Un giudizio non ha un valore nullo** (D311). Loro tornano un `value: null`
piu' uno `status` che spiega. E' la forma che permette a chi chiama di
dimenticarsi del secondo campo: legge il primo, lo trova vuoto, ci mette un
ripiego. Qui `Giudizio` e' un enum, e il valore non si legge senza aver
trattato il caso in cui non c'e'. E' la stessa lezione del gradino che e' un
processo e non un indirizzo.

**«Non basta» non e' «no»** (D312). Su un sistema che tocca il PC di qualcuno,
«l'evidenza non me lo dice» e «l'evidenza dice di no» sono opposti. Il tipo li
tiene separati per costruzione.

**Un giudizio puo' solo stringere** (D313). Questa e' la piu' importante e
l'ho scritta prima di scrivere il codice. Stamattina abbiamo chiuso un buco
nelle guardie di NOVA; sarebbe assurdo riaprirlo dalla porta di servizio
lasciando che un modello dica «tranquillo, questo comando e' innocuo».
`stringe()` prende come primo argomento cio' che ha gia' deciso la regola
deterministica: se quella vieta, esce vietato comunque. E anche il **dubbio**
stringe — nel momento in cui si decide se lasciar fare qualcosa, `NonBasta`
vale come un si'.

### La priorita' delle lettere, e perche' e' quasi gratis

Le vie d'uscita stanno in fondo all'elenco, quindi prendono sempre le lettere
piu' alte. Se il modello ha una preferenza per certe lettere — e ce l'ha, loro
l'hanno misurata — quella pendenza cade **sempre sulle stesse voci**. E cade
proprio su «non lo so», che e' la voce che si vuole scelta *di piu'*, non di
meno: nei loro numeri e' esattamente il punto in cui sono peggio del
riferimento (6 scelte sicure sbagliate su 36 contro 1).

La stessa domanda con un'evidenza priva di contenuto da' quella priorita' a
priori, e si toglie dividendo. Loro l'hanno in elenco fra le cose da fare, in
una forma piu' cara (debiasing per permutazione, un giro in piu' per ogni
ordine). Per NOVA la versione economica e' quasi gratis, e la ragione e'
architetturale: quella priorita' **non dipende dallo stato**, solo dal testo
della domanda. NOVA fa sempre le stesse domande su stati che cambiano — il
cancello delle approvazioni, la salita di gradino, la pertinenza di un ricordo
— quindi si misura una volta per forma di domanda e non si rimisura mai piu'
(D314).

### Il banco, e le otto mutazioni

1320 giudizi confrontati fra le due meta', su quattro forme di domanda, sei
politiche, sei forme di logit (piatti, uno che domina, enormi, pari merito,
uscite forti) e tre temperature. Piu' l'aritmetica sciolta e il **testo della
domanda carattere per carattere**, perche' quel testo finisce nel prompt e un
prompt diverso e' una risposta diversa.

Il Python del banco non e' una traduzione del Rust: e' una seconda scrittura
della stessa matematica, fatta dalla definizione. Due traduzioni dello stesso
testo sbagliano insieme; due scritture dello stesso conto no.

Sono passati tutti al primo colpo, e questo di solito vuol dire che il banco
non guarda. Ho mutato il Rust in otto punti — la soglia `>=` che diventa `>`,
il pareggio fra fuori scala e informazione mancante, le medie non
rinormalizzate, la softmax senza la sottrazione del massimo, il quantile
discreto, il punteggio normalizzato su `len` invece di `len-1`, la priorita'
sommata invece che tolta, l'astensione spostata in cima all'elenco. Otto rossi
su otto. Adesso ci credo.

Una cosa piccola che mi e' piaciuta trovare: con la **sola** astensione la
soglia `massimo_indisponibile` non fa mai un lavoro suo, perche' una quota oltre
la meta' mette gia' quella voce in testa da sola. Fa un lavoro suo solo sui
numeri, dove le uscite sono tre. Sta scritto nel nome della prova, cosi' chi un
giorno la togliera' credendola ridondante leggera' prima perche' c'e'.

## Centonove prove in cima, e cosa è saltato fuori spostandole

Erano centonove `test_*.py` nella radice del repository, in ordine alfabetico
e basta. Per sapere se una prova avesse bisogno del demone acceso, di un banco
costruito o di una macchina Windows vera bisognava aprirla.

Adesso stanno in `prove/`, in cinque cartelle, e la cartella risponde all'unica
domanda che ci si pone davanti a una prova che non si conosce — **cosa serve
per farla girare**: `gemelli/` (un banco Rust costruito), `demone/` (novad),
`macchina/` (Windows, uno schermo, l'audio), `progetto/` (niente: guarda il
repository stesso), `nova/` (niente: puro Python). Gli attrezzi che si lanciano
a mano sono in `attrezzi/`, i banchi di prestazione in `misure/`.

Il criterio non è tematico ed è voluto: rispecchia **come si eseguono**. La CI
ha tre giri diversi che selezionavano con tre espressioni diverse
(`test_*.py`, `test_*_rust.py test_demone_*.py`, più una riga a parte per i
dati personali); adesso ognuno nomina delle cartelle, e cosa gira dove si legge
invece di dedurlo da un modello di nome.

### Come si sposta un centinaio di file senza rompere niente

Prima di toccare, ho registrato il codice di uscita di tutte e centonove.
Dopo, li ho riconfrontati: **zero differenze**. È l'unico controllo che conta,
e per due volte mi ha salvato — la prima perché ero io a sbagliare il
confronto.

Il bug era mio e vale la pena scriverlo perché è subdolo:

```bash
python3 "$t" >/dev/null 2>&1; echo "$(basename $t) $?"    # sbagliato
```

`$(basename ...)` è una sostituzione di comando, gira in una sottoshell, e
**azzera `$?` prima che venga espanso**. Il primo giro diceva che diciassette
prove erano passate da «non provabile» a «passata», e per un attimo ci ho
creduto. Poi ne ho lanciata una a mano: usciva 2, correttamente. Il codice di
uscita va preso *prima* di qualunque altra cosa.

### Il riordino ha trovato un difetto in NOVA stessa

Questa è la parte che rende il lavoro più che cosmetico. `harness_prova.scopri`
— la funzione con cui NOVA capisce **come si prova un progetto qualunque** —
cercava gli script di prova così:

```python
soli = sorted(f.name for f in r.glob("test_*.py") if _standalone(f))
```

Solo nella radice. Finché le prove di NOVA stavano in cima, la prova
«NOVA riconosce se stessa» era verde e nessuno aveva ragione di dubitare.
Spostandole è diventata rossa, e ha detto una cosa vera: **quasi nessun
progetto tiene le prove sparse in cima**, e uno che le ordina si sentiva
rispondere che non ne aveva. Era il caso più facile scambiato per l'unico.

Adesso si guarda in cima *e* in `tests/`, `test/`, `prove/`, ricorsivamente, e
i percorsi tornano relativi alla radice invece che nomi nudi — un nome nudo non
basta più a ritrovare il file. La regola sta in una funzione sola,
`script_di_prova`, e il banco gemello **la chiama** invece di riscriverla:
c'era una seconda copia della scoperta dentro `test_harness_rust.py`, e una
seconda copia si sarebbe fermata alla radice anche dopo che l'altra ha imparato
a guardare in una cartella.

### La convenzione è tenuta da una prova, non da un documento

`prove/progetto/test_prove_ordinate.py`: un `test_*.py` rimesso in radice, o in
una cartella non dichiarata, fa rosso lì invece di sparire da tutti i giri
della CI in silenzio. Controlla anche che nessuna prova scambi la propria
cartella per la radice, e che chi importa `nova` si metta la radice nel
percorso — i due modi esatti in cui questo spostamento poteva rompere le cose.

Mi ha preso in giro subito: contiene le forme sbagliate scritte per esteso,
perché è lei a cercarle, quindi al primo giro si è trovata da sola. Adesso si
salta, con scritto perché.

## NOVA in Rust comincia a ricordare

Il demone la memoria la leggeva già: a ogni turno ripesca quel che sa e lo
mette in coda alla domanda. Non sapeva scriverci, e l'asimmetria costava più
di quanto sembri — NOVA poteva ricordare solo quello che aveva imparato
**prima** che il turno passasse in Rust, e ogni fatto nuovo aspettava un turno
Python per essere messo via.

Sei capacità: `kb.cerca`, `kb.nota`, `kb.collega`, `kb.vicini`,
`kb.dimentica`, `kb.stato`. E come per i file, nessuna riga di logica
riscritta: `nova-nodi` il vault lo sapeva già leggere e scrivere per intero —
fusione dei doppioni, frontmatter, grafo, archiviazione — e `nova-memoria`
sapeva già cercare. Il lavoro era il ponte, più le tre cose che il demone ha e
la cassetta non può avere.

**Il guardiano dei segreti sta dentro la porta**, non nel giudizio di chi
chiama. È una regola vecchia di questo progetto (D106, D110) e vale la pena
ripeterne il motivo, perché è il tipo di cosa che sembra pignoleria finché non
succede: quel che entra nel vault viene riletto in *ogni* conversazione futura,
comprese quelle in cui NOVA legge testo scritto da altri. Una credenziale lì
dentro è esposta per sempre. La prova prova a farcene entrare una e guarda due
cose: che venga rifiutata, e che il rifiuto **dica cosa ha trovato senza
ripetere quel che ha letto**.

**Archiviare un ricordo finisce nel registro delle azioni.** Il file resta —
archiviare non è cancellare — ma da domani NOVA risponde diversamente, e senza
una riga nessuno se lo ricorda.

**L'indice e la reindicizzazione** sono le tre righe dopo la scrittura più
facili da dimenticare, e dimenticarne una lascia la memoria a rispondere con
quel che sapeva prima: un difetto che si vede un turno dopo, e altrove. Stanno
in un posto solo, `con_il_disco`, e la mutazione che le toglie fa rosso.

### La prova apre il vault con l'altra metà

Il pezzo che mi piace di più: il demone scrive, e poi la prova apre quello
stesso vault **col Python**, con `Vault` di `nova/kb/store.py`, e controlla
titolo, tipo, confidenza ed etichette. Se le due metà scrivessero formati
diversi si vedrebbe il giorno che succede, invece del giorno in cui qualcuno
apre Obsidian e trova un file storto.

Ha già ripagato: l'indice si chiama `_INDICE.md`, non `index.md`, e me ne sono
accorto perché la prova ha guardato dove lo cerca il Python invece di dove mi
aspettavo io.

### Tre mutazioni

Tolto il guardiano dei segreti: rossa, e in tre punti diversi. Tolta la
riscrittura dell'indice: rossa. Tolta la reindicizzazione dopo la scrittura:
rossa sulla ricerca, che è il modo giusto di accorgersene — il nodo c'era sul
disco e NOVA rispondeva di non saperne niente.

Restano sei famiglie: `sistema` (ventidue strumenti, la più grossa), `app`,
`web`, le deleghe, lo schermo, i documenti.

## Il turno in Rust impara a lanciare un cervello che è un programma

Questa è la cosa che vale più di tutte le altre di questa settimana, e vale
per un motivo antipatico: fino a stamattina niente di quello che ho scritto
nelle ultime settimane girava sulla macchina di chi ha `claude` o `gemini` in
cima alla scala.

Metà della scala di NOVA non sta dietro a un indirizzo (D219). `locale` e
`api` sono URL: si manda un corpo, arriva una risposta. `claude`, `gemini`,
`glm` e chiunque altro sia dichiarato in `brains.cli` sono **binari**: si
lanciano, ricevono un prompt su stdin, stampano una risposta. Il turno del
demone sapeva fare solo la prima metà, e alla seconda rispondeva con una
frase onesta — «è un processo da lanciare, e il turno non sa ancora farlo».

Onesta e inutile. Perché il turno parte sempre dal **primo** gradino, e se il
primo gradino è una CLI il turno non comincia nemmeno: il guscio chiede
`agente/pronto`, si sente dire di no, e manda la domanda al Python. Ogni
messaggio. Le capacità dei file, quelle della memoria, il taglio della
conversazione, le procedure: tutto costruito, tutto provato, e su quella
macchina tutto spento.

### Attaccare, non riscrivere

Terza volta di fila, e ormai è un metodo. `nova-cervelli::cli` c'era già da
CANT-9: quali nomi provare nel PATH e in che ordine (su Windows il `.cmd`
per primo, se no si trova lo script che Windows non sa avviare), come si
compone il prompt intero per una CLI che non ha sessione, come si sostituisce
`{model}` sulla riga di comando, e perché non è pronta — con quel messaggio
che dice **prima** «riavvia NOVA» e poi «installalo», perché un processo
eredita il PATH da quando è partito e mandare a reinstallare una cosa che c'è
già è il consiglio sbagliato con la faccia di quello giusto (D193).

Mancavano due cose: leggere la dichiarazione, e lanciare il processo.

La dichiarazione ora si legge **intera** e una volta sola. Prima `Recapiti`
teneva solo i nomi delle CLI, che bastavano a riconoscere che un gradino è un
processo; ma il nome non dice *che programma è*. Andarlo a ripescare nella
configurazione al momento di lanciarlo avrebbe voluto dire rileggere il file a
metà turno, quando l'utente può averlo già cambiato dal pannello.

Il lancio sta in `nova-core::processo`, sottile apposta: il PATH, la finestra
nera di Windows che non deve aprirsi, stdin, il tetto di tempo. Una cosa che
non avrei scritto se non l'avessi pensata: **se scade, il processo si
ammazza**. Lasciarlo vivere dopo aver smesso di aspettarlo lo lascerebbe ad
agire sul computer dell'utente mentre NOVA racconta di aver rinunciato — due
padroni e nessuno che guarda.

### Due varianti, non una

`Gradino::Processo` era una variante sola per due cose diverse, e l'ho spezzata
in `Cli` e `Claude`.

Claude Code **resta** un no. Non per pigrizia: ha le sessioni (`--resume` con
l'identificativo, che sopravvive alle conversazioni), i permessi tradotti nel
suo vocabolario, il ponte MCP che gli dà gli strumenti di NOVA, il prompt di
sistema che su Windows non può viaggiare sulla riga di comando perché la riga
finisce a 8191 caratteri e il prompt da solo ne pesa ottomila. Trattarlo come
una CLI qualunque funzionerebbe — stamperebbe una risposta — e sarebbe un
Claude senza gli strumenti di NOVA e senza il filo della conversazione. Una
risposta peggiore con la faccia di quella giusta, che è la categoria di
difetto che questo progetto teme di più. Il messaggio adesso dice *quali* tre
cose gli mancano, invece di «non so farlo».

### La riga che conta è in `agente/pronto`

`pronto` è la domanda che il guscio fa prima di scegliere la strada, e la fa
prima apposta: provare e ripiegare sarebbe peggio che inutile, perché un turno
fallito a metà ha già eseguito degli strumenti e rifarlo dall'altra parte vuol
dire farli **due volte**.

Quindi per una CLI `pronto` non risponde «sì, è una CLI»: va a guardare se il
binario c'è nel PATH **adesso**. Se non c'è, risponde no con lo stesso motivo
che leggerebbe l'utente. Una mutazione che gli fa dire sì a scatola chiusa fa
rosso in due punti, ed è giusto che ne faccia due.

### La CLI finta è uno script Python

La prova nuova, `prove/demone/test_demone_cli.py`, accende `novad` vero con
una scala che comincia con una CLI finta, e la CLI finta è uno script Python
lanciato con l'interprete che sta già girando. Il motivo è banale e mi ha
fatto perdere dieci minuti a ragionarci: un `.sh` col shebang non parte su
Windows, un `.cmd` non parte altrove, e una prova che gira solo su metà delle
macchine non prova la metà che conta. La CLI finta scrive su un file quello
che ha ricevuto — il prompt e la riga di comando — che sono esattamente le due
cose che da fuori non si vedono e che, sbagliate, non danno un errore.

Diciotto controlli. Quello che mi piace di più è il quinto: al secondo turno
il prompt che la CLI riceve contiene `UTENTE: dimmi che ore sono` e
`ASSISTENTE: Ho risposto io, la CLI.` — cioè la continuità che una CLI senza
sessione non ha e che gliela dà NOVA riscrivendogliela ogni volta.

E la porta del server locale nella configurazione di prova è la **1**, chiusa
apposta: se il turno ripiegasse sull'HTTP invece di lanciare il programma, la
prova lo vedrebbe come un guasto di rete invece di passare per sbaglio.

### Due mutazioni, e una prova vecchia che aveva ragione a modo suo

Tolto il messaggio dell'assistente dalla conversazione dopo la risposta della
CLI: rossa sul secondo turno, che è il posto giusto. Svuotato lo stdin che si
manda al processo, e insieme fatto dire sempre «sì» a `pronto`: sei controlli
rossi su diciotto.

Poi `test_demone_turno.py` è diventata rossa da sola, e per un momento ho
pensato di aver rotto qualcosa. Aveva un controllo che diceva «con una CLI
davanti il turno non lo sa ancora fare», e dichiarava `claude` dentro
`brains.cli` per costruirlo. Adesso quella è una CLI dichiarata, il turno la
sa lanciare, e il binario `claude` nel container c'è davvero: rispondeva di
essere pronta, correttamente. L'aspettativa era vecchia, non il codice. L'ho
riscritta su Claude Code nativo — che è il caso che continua a dire di no — e
ho lasciato scritto nel commento perché le due cose non sono la stessa.

Restano cinque famiglie di strumenti: `sistema` (ventidue, la più grossa),
`app`, `web`, le deleghe, lo schermo. E resta Claude Code, che adesso è
l'unico gradino che il turno in Rust guarda e mette giù.

## Sei capacità che c'erano già, e nessuno le chiedeva

Questa è la famiglia `sistema`, il primo filo: appunti, volume, notifiche,
data e ora, com'è fatto il PC. È anche la scoperta più imbarazzante della
settimana.

`nova-core/src/caps_sistema.rs` esisteva da mesi. Dentro c'è il nodo di D130 —
`nova-strumenti` dichiara «copia questo testo negli appunti» con le parole di
NOVA, `nova-platform` sa farlo con Win32, e quel file è l'unico posto dove è
scritto chi fa cosa su questa macchina. C'era tutto: `impl Appunti for
Sistema`, `impl Audio`, `impl Notifiche`. E c'era anche una prova, con un
commento che ne spiegava il senso:

> Finché `capacita.rs` aveva solo `NienteSistema`, i tratti erano una
> dichiarazione d'intenti: si compilavano e non li implementava nessuno.
> Questa riga non compila se qualcuno li scollega.

La prova era giusta e passava. Solo che `caps_sistema::register` **non
esisteva**, e in `build()` nessuno chiamava quel modulo. Dal demone, gli
appunti non c'erano. Il volume non c'era. Le notifiche non c'erano. Ogni
«copiamelo negli appunti» faceva partire un processo Python.

La lezione, che è la vera ragione per cui scrivo questa voce: **provare che
due pezzi combaciano non è provare che qualcuno li usa.** La prova vecchia
guardava il collegamento; quella nuova guarda la porta, cioè chiede al demone
acceso `capabilities/list` e pretende di trovarci i sei nomi. È un genere di
controllo diverso, e mi serviva.

### Attaccare, non riscrivere — stavolta letteralmente

Cinque delle sei capacità sono venute senza una riga di logica nuova. I corpi
comuni (`leggi_appunti`, `scrivi_appunti`, `volume`, `notifica`) stavano già in
`capacita.rs`, con le loro prove; `data_e_ora` stava in `sistema.rs` col suo
banco gemello. Quel che ho scritto è la dichiarazione — nome, descrizione,
rischio, schema — e nient'altro.

L'unica cosa nuova è `racconta`: la riga con cui NOVA dice com'è fatto il PC.
E l'ho scritta con un banco gemello che chiama il **Python vero**,
`_racconta_sistema`, invece di riscriverne una copia nella prova. Una copia
direbbe «uguali» anche il giorno in cui `system.py` cambia sotto, che è
esattamente il giorno in cui una prova gemella dovrebbe accorgersi di
qualcosa.

### `sys.info` diceva meno di quel che poteva

`sys.info` c'era già e rispondeva con quattro cose: sistema operativo,
architettura, host, utente. Dall'altra parte `system_info` dice anche RAM,
dischi, batteria e da quanto il PC è acceso — ed era la capacità **più cara di
tutte**, 1.543 ms misurati, perché era una query WMI dentro una shell. È
anche quella che il modello chiede più spesso all'inizio di una
conversazione, quando vuole sapere dove si trova.

Due capacità che rispondono alla stessa domanda in due modi diversi sarebbero
state la cosa peggiore, quindi non ne ho aggiunta una seconda: ho arricchito
quella che c'è. Adesso porta il racconto *e* i numeri — il racconto per chi
legge, i numeri per chi ci deve fare un conto (D137) — e se il sistema non sa
dire com'è fatto lo scrive in un campo suo invece di restituire una risposta
più corta che sembra completa.

### Tre mutazioni, e una che mi ha ingannato

Tolta la registrazione: rossa, sette controlli su sedici. Tolta la riga
«Batteria: nessuna (è un fisso)»: rossa sul banco gemello.

La terza è quella interessante. Volevo provare che `level: 0` è una richiesta
e non un'assenza — zero è silenzio, e confonderlo con «non lo ha chiesto»
vuol dire eseguire una cosa che nessuno ha chiesto. Ho mutato
`arg_i64_opt(&args, "level")` in una versione che scarta lo zero, ho lanciato
la prova… e il controllo passava. Perché l'avevo mutata **insieme** alla
registrazione: senza `sys.volume` registrata l'errore era «capacità
sconosciuta», che non contiene la frase che il controllo cerca, quindi il
controllo passava a vuoto.

Due mutazioni insieme non sono due mutazioni: sono una mutazione che ne
maschera un'altra. Rimessa la registrazione, la terza è diventata rossa da
sola. E per questo esiste `arg_i64_opt` accanto ad `arg_u64`: perché per certi
argomenti il valore di ripiego è il difetto.

### E il guardiano ha trovato una riga vecchia

`test_crate_attaccati.py` è diventato rosso: `nova-dati` era dichiarato
scollegato, e adesso `nova-strumenti` lo usa per scrivere «8.00 GB». Quella
prova fallisce in tutte e due le direzioni — un crate scollegato che non si
dichiara, *e* un crate dichiarato scollegato che nel frattempo è stato
attaccato — ed è la seconda volta che il secondo caso mi accorcia l'elenco da
solo. Dieci crate ancora da attaccare. *(Qui avevo scritto «nove» a memoria:
contati il 22 settembre sono dieci.)*

Il resto della famiglia `sistema` sono `type_text` e `press_keys` — che
vogliono la guardia sul fuoco, perché fra l'approvazione e il momento in cui
i tasti partono la finestra davanti può cambiare (D143) — e il promemoria
nell'Utilità di pianificazione, che in Rust non c'è ancora.

## La tastiera, e una porta sul retro accanto alla guardia

Secondo filo della famiglia `sistema`: `type_text` e `press_keys`, cioè le
sole due capacità di NOVA che **non hanno un bersaglio**. Un file ha un
percorso, una notifica va all'utente, gli appunti sono uno solo. I tasti no:
il sistema li consegna a chi ha il fuoco *in quel millisecondo*, e fra
l'approvazione di una persona e l'invio il fuoco può essersi spostato.

Tutto questo lo sapevo già — è D143, e c'è una prova su Windows che scrive
solo in una finestra che apre lei. Quello che non sapevo l'ho trovato leggendo
il Python per portarlo.

### La porta sul retro

`type_text` fa così: prova `nova-tastiera` con `--dove <handle>`, e se il
binario non c'è ripiega sulla libreria `keyboard`, e poi su SendKeys. Il
binario esce con 0 se ha scritto, 4 se il fuoco era sbagliato *prima* di
cominciare, 2 se la combinazione non ha senso — e **1 se si è fermato a
metà**: il fuoco passato a un'altra finestra fra un blocco di trentadue
caratteri e l'altro, oppure una finestra con privilegi più alti che rifiuta
gli eventi.

Il Python gestiva lo 0, il 4 e il 2. Per tutto il resto tornava `None`. E
`None`, per chi chiamava, voleva dire «il binario non c'è» — quindi
ripiegava su `keyboard.write(text)` e **riscriveva tutto il testo da capo**.
Nella finestra che nel frattempo aveva preso il fuoco. Che è, per
definizione, quella sbagliata.

Cioè: la guardia di D143 fermava il binario esattamente quando doveva, e la
riga subito dopo la aggirava, nel solo caso per cui la guardia esiste.

La correzione è piccola e la regola che c'è dentro no: **si ripiega solo se
il binario non è partito**. Un `OSError` al lancio vuol dire che non c'è; un
codice d'uscita diverso da zero vuol dire che c'era, ha fatto qualcosa, e si
è fermato — e quel che ha fatto non si può sapere da fuori. Anche il tempo
scaduto è un guasto: il binario era partito.

La prova, `prove/nova/test_ripiego_sistema.py`, non preme niente: finge
il binario, la finestra davanti e la libreria `keyboard`, e guarda chi viene
chiamato. Gira su qualunque macchina. Sul codice di prima: nove rossi su
dodici.

### Nel demone, la stessa regola in un posto dove si prova

Nel demone le due capacità sono `sys.digita` e `sys.tasti`, pericolose, con
un'anteprima che **nomina la finestra** — «La finestra è: «Documento
importante - Word» (WINWORD.EXE)» — perché è l'unica cosa con cui chi approva
può decidere.

La guardia sta in `nova_strumenti::capacita`, nei corpi comuni `digita` e
`premi`, dietro un tratto `Tastiera` come gli altri. Guardano chi c'è
davanti; se non c'è nessuno non premono niente; agiscono **legati a quella
finestra**; la nominano nella risposta; e un errore a metà torna com'è. Non
c'è un ripiego da sbagliare, perché non c'è un ripiego. E si prova con una
tastiera finta che sposta il fuoco sotto i piedi — il caso per cui la
guardia esiste, che su una macchina di compilazione non capita mai da solo.

E il controllo del fuoco, che stava scritto dentro il binario
`nova-tastiera`, è diventato `nova_platform::tastiera::fuoco_sbagliato`: il
demone ne avrebbe scritta una seconda copia, e due copie della stessa guardia
sono il modo in cui se ne corregge una e si lascia l'altra.

### E un messaggio con trenta spazi dentro

Leggendo `tastiera.rs` ho trovato due messaggi d'errore così:

```
mentre scrivevo: mi sono                              fermato
```

Una continuazione di riga persa per strada: il `\` a fine riga non c'era più,
e gli spazi dell'indentazione erano finiti dentro la stringa. È il messaggio
che il modello legge quando il fuoco scappa a metà testo. Codice
`#[cfg(windows)]`, quindi l'ho controllato con `cargo check --target
x86_64-pc-windows-msvc` prima di spedirlo — la volta in cui non l'ho fatto sta
in `dove_ho_sbagliato.md`.

Otto capacità di `sistema` su ventidue nel demone. Le altre quattordici sono
il promemoria e le tre attività pianificate (che vogliono l'Utilità di
pianificazione in Rust), più le automazioni e le riparazioni, che sono Python
per natura: generano ed eseguono codice Python.

## Applicazioni e processi, e sette ripieghi passati uno per uno

La famiglia `app`: aprire un programma, elencare quelli installati, vedere i
processi, portare davanti una finestra, chiudere. Sei strumenti, tutti
Python, con i corpi già in `nova-platform` — li usavano i binari
`nova-processi`, `nova-finestre` e `nova-app` che il Python lanciava.

### Le regole in un posto, e il Python vero sul banco

Il pezzo che pesa è `bersagli`, cioè chi risponderebbe a «chiudi notepad».
È D141: la strada vecchia incollava il nome dentro un `-like` di PowerShell,
e su una macchina vera `*` selezionava tutti e 292 i processi. Adesso è una
sottostringa, sul nome del processo e sui titoli delle sue finestre, e un
testo vuoto non trova niente.

L'ho portato in `nova_strumenti::app` insieme al resto — gli alias, il taglio
dichiarato dell'elenco delle applicazioni, l'anteprima della chiusura con i
titoli e l'avviso sull'asterisco, la tabella dei processi — e l'ho messo sul
banco gemello **contro le funzioni vere di `apps.py`**, fingendo solo la
macchina: `_processi_rust`, `_finestre_rust`, `_app_rust` e il modulo
`psutil`. Tre macchine finte, quella di D141 compresa, con l'asterisco vero
in un titolo del Blocco note.

Una cosa che non sapevo e il banco mi ha fatto verificare: la memoria a
mezzo mega esatto. Python scrive `{0.5:8.0f}` come `0` e `{2.5:8.0f}` come
`2` — arrotonda al pari. Rust, formattando, fa lo stesso. Ho messo i tre casi
nello scenario apposta, perché «probabilmente uguale» non è un confronto.

### Nomi che non si confondono

Nel demone la famiglia si chiama `app.*`, non `proc.*`, e non per gusto:
`proc.*` esiste già ed è un'altra cosa — i processi che **il demone**
supervisiona e fa ripartire. `app.processi` lo dice nella descrizione, che è
la riga su cui il modello sceglie.

E `list_windows` non è diventata una seconda capacità: `ui.windows` c'era
già, e adesso ha un `filter`. È la stessa scelta di `sys.info`: due risposte
alla stessa domanda sono il modo in cui il modello ne sceglie una a caso.

Una cosa sola in più rispetto al Python, dichiarata: `app.chiudi` toglie il
demone stesso dai bersagli. «Chiudi nova» è una richiesta che può arrivare, e
senza questa riga il demone si fermerebbe a metà del giro — i processi dopo
il suo resterebbero vivi, e chi ha chiesto non riceverebbe **nessuna**
risposta, nemmeno quella che dice cosa non è andato.

La prova col demone vero chiude davvero un processo: una copia di `sleep`
che si chiama `novabersaglio`, perché chiudere per nome qualcosa che potrebbe
avere un omonimo sulla macchina non è una prova, è un rischio.

### Il ripiego, passato ovunque

Ieri ho scritto in `dove_ho_sbagliato.md` che un ripiego deve distinguere
«non c'è» da «c'era e si è fermato». Oggi, aprendo `apps.py`, la stessa forma
era lì: `open_application` ripiegava su `Start-Process` anche quando
`nova-processi` andava in **tempo scaduto** — cioè quando il programma poteva
essere già partito. Word lento la mattina, e se ne aprivano due.

Allora li ho passati tutti. Sette punti in cui il Python lancia un binario
con un ripiego:

| dove | cosa fa il ripiego | ripetuto è un danno? |
| --- | --- | --- |
| `type_text`, `press_keys` | riscrive / ripreme | **sì** — corretto ieri (D322) |
| `open_application` | rilancia il programma | **sì** — corretto oggi |
| `set_volume` | dopo un «muto» riuscito, preme il tasto che **inverte** | **sì** — corretto oggi |
| appunti, lettura e scrittura | rilegge / riscrive lo stesso testo | no |
| elenco finestre, app, processi | rilegge | no |
| Cestino | riprova a spostare un file che non c'è più | no — ma se il binario va in tempo scaduto *dopo* averlo spostato, dice «non riuscito» a una cosa riuscita |

Il volume è quello che mi ha sorpreso di più. Il ripiego di fondo è il tasto
«muto» di Windows, che non imposta: inverte. Se `nova-volume` metteva il muto
e poi falliva sul livello, il Python ripiegava — e rimetteva il suono. Il
contrario esatto della richiesta.

La regola, adesso scritta in tutti e tre i posti: **si ripiega solo se non è
successo niente**. Per il volume si può sapere passo per passo, perché ogni
passo è un processo a sé; per la tastiera no, e quindi ogni uscita diversa
da zero è un guasto.

Le due prove dei ripieghi si chiamano adesso `test_ripiego_sistema.py` e
`test_ripiego_app.py`: il soggetto non è la tastiera, è la regola.

Tre famiglie e mezzo su otto nel demone. Restano `web`, le deleghe, lo
schermo, i documenti, e il pezzo di `sistema` che vuole l'Utilità di
pianificazione.

## Claude Code parte dal demone

Il punto 1 dell'ordine deciso con Gio stamattina, e il più importante per lui:
la sua scala comincia con `claude`, e fino a oggi ogni suo messaggio passava
dal Python. Da adesso no.

### Cosa c'è voluto, e cosa c'era già

Quasi tutto c'era, sparso. `nova_cervelli::claude` sapeva comporre la riga di
comando (con le opzioni MCP **prima** del prompt, per via di `cmd.exe`), il
prompt di sistema, l'ultima domanda dell'utente. `nova-guasti` sapeva
raccontare un Claude che si ferma: la quota, il tetto dei turni, l'opzione
che non conosce. `nova-mcp` sapeva scrivere la domanda dello sportello dei
permessi e la risposta che Claude Code sa leggere.

Mancavano: leggere la configurazione di Claude con gli stessi ripieghi del
Python, leggere il suo JSON anche quando ha un avviso davanti, tenere la
sessione, scrivere il collegamento MCP, e lanciarlo dal turno.

La **sessione** sta nella `Sessione` del demone, in memoria: il Python la
scriveva su un file perché lanciava un processo per messaggio, e il demone
resta acceso. Si chiude con tutte e due le porte del «ricomincia» — e qui una
mutazione mi ha detto una cosa: il controllo che avevo scritto passava anche
togliendo la riga che chiude la sessione, perché provava `dimentica`, che
butta la conversazione intera, e non `nuova: true`, che la svuota tenendola.
Due porte, un controllo solo. Adesso sono due.

Il **collegamento MCP** lo scrive il demone: sé stesso attraverso il ponte
`nova --endpoint … mcp`, e il server Python **copiato** dal collegamento che il
Python ha già scritto nel vault — non ricostruito, perché il comando giusto
per avviarlo lo sa chi l'ha scritto. Quel server porta ancora il browser, le
deleghe, `harness_*`: si svuota man mano che le famiglie arrivano di qua.

Lo **sportello dei permessi** adesso è nel demone: `approvazione.claude`,
con i campi che manda Claude Code e la risposta nel suo formato, sopra la
stessa attesa di `approvazione.chiedi` — una coda sola, perché due code
vorrebbero dire che l'interfaccia ne guarda una.

### La porta da cui entra Claude

Scrivendo la prova per lo sportello ho chiamato il demone come lo chiama
Claude Code — `tools/call` — invece che come lo chiamano le altre prove —
`capabilities/call`. E da lì un testo tornava **serializzato in JSON**: tra
virgolette, con gli a capo scritti `\n`. La tabella dei processi arrivava a
Claude come una riga sola. E la risposta dello sportello — che Claude deve
leggere come JSON — arrivava come una stringa che *contiene* JSON, cioè
illeggibile.

Valeva per tutte le capacità che rispondono con un testo, comprese le
venti che ho aggiunto nelle ultime due settimane. Nessuna prova se n'era
accorta perché nessuna guardava da quella porta. Il turno del demone no: la
stessa distinzione l'aveva già fatta `MondoVero::esegui`. Adesso un testo
resta testo anche verso Claude, e `test_demone_claude.py` passa da `tools/call`
apposta.

### Due volte il guardiano dei doppioni

`test_niente_due_volte.py` è diventato rosso due volte in questo lavoro, e
tutte e due le volte aveva ragione.

La prima: avevo scritto in `nova_cervelli::claude` la domanda dello sportello,
il suo peso e la risposta a Claude — `in_chiaro`, `rischio`,
`risposta_permesso` — con tanto di banco gemello. Esistevano già, in
`nova-mcp`, già confrontati col Python. Li ho tolti e ho usato quelli. La
seconda: `AUTONOMIA_PREDEFINITA`, che sta già nei valori di fabbrica di
`nova-strumenti`.

La prima è la terza volta che questo registro vede lo stesso errore — riscrivere
ciò che c'è — e sta in `dove_ho_sbagliato.md` con la cosa che cambio.

### E le stringhe coi buchi

Leggendo `memoria.rs` per trovare dove sta il vault, ho visto un messaggio con
dentro trenta spazi: lo stesso guaio della tastiera, una continuazione di riga
persa. Stavolta il giro l'ho fatto subito: sei stringhe in tutto, quattro delle
quali erano **descrizioni degli strumenti della voce**, cioè le righe su cui il
modello decide cosa usare. Corrette, e c'è una prova che le cerca in tutto il
Rust (D325).

### La prova

`prove/demone/test_demone_claude.py`, 28 controlli. Il Claude è finto: uno
script che si ricorda la riga di comando e la domanda, e risponde come Claude
Code con `--output-format json` — con un avviso di aggiornamento davanti,
perché è una cosa che succede. Si guarda che la domanda arrivi su stdin e non
sulla riga, che il prompt di sistema viaggi in un file e solo all'apertura, che
la sessione si riprenda, che il collegamento abbia i due server giusti e lo
sportello sia quello del demone, e che una quota finita si dica come quota e
un tetto dei turni dica qual è e come si alza. Tre mutazioni, tre rossi — dopo
aver aggiunto la seconda porta del «ricomincia».

Il processo lanciato adesso muore con chi lo aspetta: un «ferma» che lascia
Claude ad agire sul computer non è un ferma.

## Il web senza browser, e un lettore di pagine di troppo

Sei capacità nuove nel demone, per tre famiglie piccole che mancavano:
`rete.cerca`, `rete.leggi` e `rete.apri` (gli strumenti web del Python che
non usano il browser), `fs.cartelle` (`known_folders`), `kb.procedure` e
`kb.procedura_dimentica` (D326). Nella tabella di `verso_la_beta.md` il web
passa da 0 a 3 su 3, la memoria da 6 a 8 su 8, i file da 12 a 13 su 14.

Si chiamano `rete` e non `web` apposta: il browser guidato arriverà coi suoi
nomi, e una famiglia sola per due cose diverse il modello la usa a caso.

### Dove sta cosa

Come per le altre famiglie, nel demone c'è la rete e basta. Cosa si chiede a
DuckDuckGo, come si leggono i risultati e cosa si dice di una pagina
scaricata stanno in `nova_browser::scaricata`, accanto ai raschiatori che
c'erano già; per questo `nova-browser` adesso è attaccato al demone, mentre
`nova-cdp` aspetta il browser guidato. L'elenco delle procedure e il
dimenticarle stanno in `nova_strumenti::procedure`.

Le procedure si leggono **come stanno nel file**, non come `Ricetta`: la
`Ricetta` tiene i campi che servono a ritrovare una procedura, e riscrivere
l'archivio da lì avrebbe perso gli altri e scritto `12.0` dove Python aveva
scritto `12`. Il banco lo guarda nel modo più severo che c'è: dimentica la
stessa voce con il Python vero e col Rust, e confronta **il testo dei due
file**.

Per scriverlo come Python servivano due cose che `nova-pitone` non aveva:
`json.dumps(indent=1)` e i numeri con la virgola come li scrive `repr` —
`1e+16`, `1e-05`, `3.0` (D328). La seconda l'ha trovata il banco, al primo
`1e16` nel corpus.

### Quattro differenze, dette

- Una pagina `text/html` senza `charset` si legge UTF-8. `requests` la
  legge Latin-1, e ogni lettera accentata diventa due caratteri sbagliati.
- Una ricerca che non trova niente dice perché, **motore per motore**. Il
  Python ingoia gli errori di rete e dice sempre «non ho riconosciuto i
  risultati» — la stessa bugia che il suo commento racconta di aver già
  pagato una volta.
- Dimenticare una procedura si annulla: prima si mette da parte l'archivio,
  e `annulla.uno` lo rimette. L'anteprima dice il prezzo: una procedura
  imparata nel frattempo sparirebbe con l'annullamento.
- Il proxy si sceglie come lo sceglie `requests`, `no_proxy` compreso — il
  cliente HTTP di casa da solo lo ignora, e mandava attraverso il proxy anche
  una pagina su `localhost` — ma senza leggere quello impostato in Windows.

### Due lettori di pagine

Cercando quale `a_testo` usare per `rete.leggi` ne ho trovati due: uno in
`nova-browser`, uno in `nova-strumenti` con la sua tabella di duemila entità.
Il secondo lo usava solo il proprio banco, e sbagliava due casi che il primo
sa fare. Tolto, il suo corpus passato al banco del browser coi due casi in
più, e il guardiano dei doppioni adesso guarda anche il **contenuto** delle
tabelle grandi, perché dai nomi non poteva vederlo (D327). La storia sta in
`dove_ho_sbagliato.md`.

### Le prove

- `prove/gemelli/test_browser_rust.py`: una sezione nuova, sette controlli —
  tredici pagine scaricate con una `requests.models.Response` vera, sei
  indirizzi da completare, nove aperture, sei elenchi col Chrome guidato
  finto per vedere quanti risultati chiede il Python.
- `prove/gemelli/test_strumenti_rust.py`: otto elenchi di procedure, cinque
  archivi riscritti confrontati byte per byte, due case per le cartelle note.
- `prove/demone/test_demone_rete.py`, 21 controlli dalla porta di Claude
  Code (`tools/call`): un server HTTP su 127.0.0.1, un proxy finto
  nell'ambiente e 127.0.0.1 in `no_proxy`. La pagina deve arrivare, dopo il
  rimando e in UTF-8; la ricerca deve fallire e dire che i motori non hanno
  risposto; e una procedura dimenticata deve tornare con `annulla.uno`.

Quindici mutazioni, una alla volta e ricostruendo fra l'una e l'altra:
quindici rossi.

## Lo schermo, senza `mss`

`schermo.cattura` nel demone (D329): lo screenshot del Python, con GDI al
posto di `mss` e di Pillow. Nella tabella di `verso_la_beta.md` lo schermo
passa a 1 su 1; delle famiglie piccole restano le deleghe, che vogliono prima
il router.

I pixel sono quelli veri: il filo che cattura si dichiara consapevole dei DPI
per monitor, e una finestra si prende coi bordi che disegna DWM. La cattura
vera l'ho potuta provare solo compilando per Windows (`cargo check --target
x86_64-pc-windows-msvc -p nova-platform`); la prova col demone, su Windows,
controlla che esca un PNG col nome giusto e che `annulla.ultimo` lo tolga,
e altrove che si dica che non si sa fare.

Il resto — dove, con che nome, quale finestra, cosa si dice — lo confronta
il banco degli strumenti con lo `screenshot` vero del Python, fingendo solo
`mss`, l'orologio e il demone a cui il Python chiede le finestre.

### Due cose trovate per strada

- Le anteprime del demone adesso usano le parole dichiarate in
  `nova-strumenti` (D330). Per `rete.apri`, ieri, le avevo riscritte a mano:
  l'adattatore stava nel banco e non nella libreria.
- Il banco degli strumenti gira in `Europe/Rome`. In UTC, dove girano la
  macchina delle prove e la CI, una mutazione sullo stampo del nome non si
  sarebbe vista, e con lei nessun errore di fuso in nessuna delle cinque cose
  che passano dall'ora locale.

Sei mutazioni, sei rossi — una solo dopo aver spostato in `nova-strumenti`
la scelta del nome del file, che il demone e il banco si scrivevano ognuno
per conto suo. Via anche un avviso di compilazione in `nova-voce` che
compariva a ogni build.

## Le deleghe nel demone, col Router intero

`cervelli.delega`, `cervelli.stato` e `cervelli.secondo_parere` (D331): le
ultime tre delle famiglie piccole. Nella tabella di `verso_la_beta.md` le
deleghe passano a 3 su 3.

Era la più grossa delle tre, perché dietro c'è il `Router` Python: la regola
che fa salire per categoria, il tetto di spesa con la prenotazione, le pause
per quota, i ripieghi su un altro fornitore. La matematica stava già in
`nova-scala`; il giro no. Adesso c'è anche quello, in `nova_scala::delega`,
sopra un tratto che sa solo chiedere a un cervello. È la stessa cucitura del
turno: cio' che decide si prova con un mondo finto, e il mondo vero è
corto.

### Il banco gioca a scacchi col Router

Sei partite, ognuna una configurazione, un copione per ogni cervello finto e
una fila di mosse — delega, secondo parere, stato, l'orologio che avanza, un
cervello che si spegne. Le gioca il `Router` vero con gli strumenti veri di
`deleghe.py`, e le gioca il Rust; si confronta tutto: cosa torna a chi ha
chiesto, cosa si scrive nel registro, cosa arriva a ogni cervello, lo
storico, la spesa, le prenotazioni, le pause. Il primo giro aveva quattro
rossi, tutti per la stessa ragione: in Python la traccia di un sostituto
nello storico e quella restituita sono **lo stesso oggetto**, e il motivo
«(ripiego: …)» scritto sull'una compare anche nell'altra.

### Un difetto del Python

Portando i ripieghi l'ho visto leggendo: ogni sostituto ripiegava a sua volta,
e i sostituti di un sostituto comprendono il gradino di partenza. Con
`solo_locale` acceso l'ho provato: 998 deleghe nello storico, e la risposta
del locale solo quando Python alza `RecursionError`. Corretto da tutte e due
le parti — un ripiego non ripiega — e c'è una partita apposta.

### La scala letta come la legge Python

Per delegare servono campi che il turno non usava, e leggendoli ho visto che
il demone li leggeva diversi (D332, e la voce in `dove_ho_sbagliato.md`).
Adesso la scala di fabbrica è estratta da Python e sta sotto a quella
dell'utente, come fa `_merge`.

### Nel demone

Chiedere a un gradino è un giro del turno con un messaggio solo, fatto da
`MondoVero`: niente strade nuove per parlare con un indirizzo, una CLI o
Claude Code. Il giro adesso dice anche se è finito per quota, e quanto è
costato. `prove/demone/test_demone_cervelli.py`, 17 controlli, con due
server OpenAI finti — uno risponde 429 alla prima domanda — e un Claude
Code finto: si guarda cosa arriva al cervello (un messaggio, niente prompt
di sistema, niente strumenti), che la regola faccia salire, che la quota
metta in pausa e si ripieghi su un altro fornitore, che in pausa non si
bussi, che a Claude si deleghi con una sessione nuova e un file di prompt
suo, e che un server spento non sia «pronto».

Diciassette mutazioni, una alla volta e ricostruendo fra l'una e l'altra:
dodici sul giro e sulla lettura della scala, cinque nel demone. Tutte rosse,
una solo dopo aver aggiunto al banco la mossa che la guardava — il secondo
parere in cui tutti e due i gradini salirebbero allo stesso.

## Le conferme nel demone

Finite le famiglie piccole, avevo scritto a Gio che gli strumenti pericolosi,
quando il turno gira nel demone, partono senza chiedere. Era vero, ed era
peggio di così: non chiedeva **nessuna** delle due porte da cui arriva un
modello. Il turno del demone non guardava il livello di autonomia, e Claude
Code — che il server `nova-core` lo ha tutto fra gli strumenti che usa senza
chiedere — poteva lanciare `shell.exec` senza che nessuno lo sapesse. Questo
valeva anche quando il turno lo faceva il Python.

Adesso chiedono tutte e due, con la regola del Python (D333). E guardando
come si risponde ho trovato altre due cose:

- **Un modello poteva approvarsi da solo.** `approvazione.rispondi`, il
  bottone «consenti», stava nell'elenco degli strumenti di Claude Code. Adesso
  i modelli non lo vedono, e se lo chiamano lo stesso si sentono dire di no.
- **Non c'era un bottone.** Nel guscio in Rust una richiesta di permesso
  accendeva l'orb su «aspetto un tuo ok», e poi niente: dopo dieci minuti
  scadeva, e scaduta vuol dire no. Adesso la chat si apre da sola con una
  carta — cosa sta per succedere, «Sì, fallo», «No» — e dal terminale c'è
  `nova permessi`.

La terza porta, quella da cui chiamano il guscio e la riga di comando, resta
senza domande: lì chiama la persona. È anche la porta da cui stanotte è
partito lo spegnimento, e va detto: `nova call` si fida di chi lo lancia,
come un terminale.

`prove/demone/test_demone_permessi.py`, 15 controlli, con un cervello finto
che chiede lo strumento scritto nella domanda e un filo che fa da persona.
La carta l'ho guardata in un Chromium senza finestra, con un Tauri finto:
due richieste, una della persona e una di una prova — che non deve
comparire — un clic su «Sì», una decisa altrove e una scaduta.

## Il browser di NOVA nel demone

Gli otto `web_*` che Claude Code usava dal server Python adesso sono del
demone (D334). Era la famiglia più grossa fra quelle rimaste, ma quasi tutto
c'era già: i nove copioni che girano nella pagina in `nova-browser`, la
connessione in `nova-cdp`. Mancava il braccio che li mette in fila — avviare
il browser col profilo di NOVA, aprire una scheda, aspettare che carichi,
consegnare un file in una connessione sola — e la frase che torna al modello.

La frase l'ho confrontata coi metodi `web_*` veri di `ServerKB`, con un
browser finto che riporta l'esito del copione: 27 casi, più le sei strade
dopo un incolla. Per le etichette serviva il `repr` di Python, che sceglie le
virgolette guardando il contenuto: `aria-label="l'invio"` e non
`aria-label='l\'invio'`. Adesso sta in `nova-pitone`.

Il braccio l'ho provato su un Chromium vero, senza finestra, con una pagina
servita dalla prova: aprire, cercare, premere per testo, scrivere, una tabella,
un incolla che la griglia si prende e uno che il campo riceve con
`insertText`, un file consegnato senza finestra di dialogo, e il registro
delle azioni che sa su quale pagina si è premuto.

### Due cose che il Python sbaglia, trovate dalla prova

- `web_apri` diceva il titolo della scheda **appena creata**, cioè vuoto.
  Adesso quello della pagina caricata, e l'indirizzo dove si è arrivati.
- Alla seconda esecuzione la prova è diventata rossa: le prime mosse
  finivano su una pagina bianca. Il documento vuoto di una scheda nuova dice
  `complete` prima che la navigazione cominci, e l'attesa si fermava lì. Il
  Python ha la stessa attesa, e lo stesso difetto quando il browser è lento.

## Leggere un documento, dal demone

`documenti.leggi` è `read_document` del Python (D335), in un crate suo
con un banco che legge gli stessi file dalle due parti: testo con gli a capo
di Windows e byte rotti, un Word costruito apposta per essere scomodo —
celle unite in orizzontale e in verticale, un collegamento, una revisione,
una tabulazione, un salto di pagina — un foglio di calcolo con tre fogli, e
PDF di tutti i tipi.

Il Word è stato verde al primo colpo, e non me lo aspettavo: le regole di
`python-docx` sono piene di eccezioni, e le ho scritte leggendo il suo
sorgente invece che la sua documentazione. Le mutazioni dicono se il banco
le guarda davvero.

### Due cose sui PDF cifrati

- La parte Python aveva un difetto: `pypdf` non solleva quando la password
  è sbagliata, torna zero, e il controllo guardava solo l'eccezione. Un PDF
  chiuso da una password diventava una fila di pagine «illeggibili».
  Corretto.
- La parte Rust ha un limite, e resta: la libreria sotto `pdf-extract` non
  apre la cifratura dei programmi di oggi, nemmeno quando per leggere non
  serve una password — gli estratti conto sono così. Adesso lo dice. La cura
  è `mupdf`, che serve comunque all'harness; è una decisione da prendere con
  Gio, perché su Windows vuole libclang per compilarsi.

### mupdf, misurato e lasciato fuori

Gio ha scelto di tenere `pdf-extract`. Quel che si è misurato, perché la
domanda tornerà con l'harness:

- **Qui (Linux) `mupdf` 0.8 funziona**: un minuto e mezzo di compilazione,
  5,6 MB di binario con i soli caratteri di base, e legge tutti i PDF cifrati
  del banco — anche quelli AES — e dice «protetto» solo per quelli con una
  password vera. Senza i caratteri di base il testo esce vuoto: servono.
- **Sul PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X) no.** `libclang` si procura senza permessi con
  `pip install --user libclang` (la DLL sta in `clang/native`, e
  `LIBCLANG_PATH` punta lì). Ma la 0.8 usa nel suo involucro C un
  inizializzatore vuoto (`{}`) che il compilatore di Visual Studio 2019
  rifiuta, e la 0.5 — che non lo usa — si ferma dentro il progetto di MuPDF,
  quando `bin2coff` deve incorporare i caratteri. Serve Visual Studio Build
  Tools **2022**; la CI su `windows-latest` lo ha già.

## 26 settembre 2026 — L'harness, prima fase: la finestra

Discusso con Gio cosa deve avere (docs/harness.md), approvata la bozza
(docs/harness_bozza.html), e fatta la prima delle cinque fasi: la finestra
nel guscio, con i file a sinistra, l'editor a schede al centro e la chat a
destra.

L'editor è Monaco, e non sta in git: lo scarica `build.rs` a versione
fissata, controllando l'impronta del registro npm (D336). Per sapere cosa
tenere l'ho aperto in Chromium e ho guardato cosa chiedeva: 15 MB dei 25 del
pacchetto. La traduzione italiana di Monaco non è un modulo, e chiesta al
suo caricatore lo lascia ad aspettare per sempre: l'editor non partiva, e
senza la prova nel browser me ne sarei accorto sul PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X).

NOVA ci apre i file con lo strumento che ha già (D337). `harness_apri`
guarda `finestra.json` per sapere se la finestra dell'harness è viva; il
guscio ci scrive il suo pid e segue il puntatore della sessione, e lo
strumento non cambia di una riga. Me ne stavo accorgendo tardi: la finestra
in Qt mostra i PDF con le pagine vere e ha il pannello delle proposte, e
prendersi tutto avrebbe voluto dire un passo indietro per chi studia su un
PDF. Quindi PDF, Word e HTML vanno ancora là, accesa dal guscio, finché la
quarta fase non li porta qui.

La chat dell'harness è la stessa dell'orb, e con la domanda manda cosa è
aperto e cosa è selezionato, in coda come la postilla della voce (D338). Per
metterlo lì sono passato da `demone::turno`, e ho trovato che la voce, nel
demone, aveva **una conversazione sua**: il guscio passava «voce» come nome
di sessione invece della bandierina, quindi la postilla con i marcatori di
chiusura non arrivava mai al cervello. Corretto.

La pagina l'ho provata in Chromium con un `__TAURI__` finto: aprire una
cartella, espandere, aprire un file, scrivere, salvare, selezionare due
righe e chiedere (il contesto arriva con le righe giuste), cliccare
`src/main.rs:3` nella risposta, l'anteprima del Markdown con una tabella,
un PDF aperto da NOVA, un file cambiato da fuori — pulito si ricarica,
sporco chiede — e la sessione ritrovata dopo aver ricaricato la pagina. E
tutto di nuovo senza Monaco, col foglio semplice.

Lo sportello dei permessi è uscito dalla nuvoletta ed è andato in
`permessi.js`: le conversazioni sono due finestre, e una carta scritta due
volte è una carta che un giorno dice due cose diverse. Il Markdown ha
imparato le tabelle, e per i documenti unisce le righe in paragrafi.

## 26 settembre 2026, sera — L'harness, seconda fase: le proposte

Quando NOVA propone una modifica, adesso la si guarda nell'harness: la
finestra si apre sul confronto, dentro l'editor, e nella chat compare una
carta con i file e le righe che cambiano. Si accetta tutto, o a pezzi, o si
ritocca il lato destro prima di accettare; oppure si applica **e prova**, e
se cade un test che passava tutto torna com'era (D339).

La proposta resta quella che scrive `harness_proponi` in Python: un file
accanto alle sessioni, che adesso il guscio sorveglia. Il testo come
sarebbe lo calcola la stessa `rifai` che applica, gia' gemella del Python;
in piu' tiene gli a capo di Windows e l'ultima riga senza a capo. Gli a
capo li perdeva anche l'applicazione del Python, quella che usa NOVA con
`harness_applica`: un file di Windows toccato in una riga tornava sul disco
con tutti gli a capo cambiati. Corretto anche li', con la sua prova.

A scrivere e' il demone, con quattro capacita' che sono bottoni della
persona e che un modello non vede. La prova vera l'ho fatta sul disco, con
un progetto finto e il suo script di prova, e ha trovato una cosa che non
avrei immaginato: dopo aver rimesso un file com'era, la prova seguente
cadeva lo stesso. Python decide se ricompilare un modulo guardando data e
dimensione del sorgente; `a + b` e `a - b` hanno la stessa lunghezza, e il
file rimesso con la data di adesso sembrava ancora quello rotto. La copia
adesso si fa con la data, come `shutil.copy2`.

E il rovescio, peggiore, l'ha trovato lo stesso banco rilanciato: la
modifica rotta scritta nello stesso secondo in cui la prova di prima aveva
compilato il modulo **passava le prove**, perche' Python eseguiva la copia
compilata vecchia. Le prove adesso girano con una cartella di compilati
nuova ogni volta, dalle due parti: anche `harness_applica` del Python, che
NOVA usa da sola, aveva lo stesso buco. Una prova in Python lo riproduce a
colpo sicuro, rimettendo al file la data di prima.

Il conto «+3 −1» e' una sottosequenza comune piu' lunga, con le righe
uguali in testa e in coda tolte prima; oltre un certo prodotto di righe si
conta alla grossa, e una prova lo dice. Le mutazioni ne hanno trovate due
che le prove non vedevano, e adesso le vedono.

## 26 settembre 2026, notte — L'harness, terza fase: il terminale

Il pannello di sotto dell'harness ha il terminale: una console vera, con la
shell di tutti i giorni, nella cartella del progetto (D340). La prova in
Rust apre una console, ci scrive, e controlla che arrivi quel che la shell
risponde — accenti compresi — e che dall'altra parte ci sia davvero un
terminale e non un tubo.

Accanto, «Comandi di NOVA»: quello che NOVA esegue con `shell.exec`, dove,
con che esito e cosa ha scritto. Il terminale resta di Gio; e dentro il
terminale i tasti sono della shell — Ctrl+W, che nell'harness chiude una
scheda, li' cancella una parola.

Una cosa trovata solo aprendo la pagina: xterm.js, trovato il caricatore di
Monaco, si registrava come modulo invece di mettersi dove la pagina lo
cercava, e il terminale non c'era. Per il tempo di caricarlo, il caricatore
di Monaco si mette da parte.

Deciso con Gio: le automazioni passano in Rust, e gli script che NOVA si
scrive restano in Python. Le riparazioni si decidono quando ci si arriva.

## 27 settembre 2026 — L'harness, quarta fase: PDF, Word, HTML

Prima un giro di CI rosso, e per una ragione che non c'entrava col codice:
la prova della documentazione guarda la data dell'ultima voce del diario, e
le tre voci dell'harness le avevo scritte senza. Per lei il diario era
fermo al 19. Adesso le voci hanno la data, anche questa.

Poi la prima metà della quarta fase (D341). Il PDF si disegna con pdf.js,
il Word si scrive paragrafo per paragrafo e si salva con la chirurgia di
`nova-docx` — l'ho riaperto con python-docx dopo averlo salvato, e i
paragrafi, gli stili e la tabella c'erano —, l'HTML si guarda disegnato
accanto al sorgente, e le immagini si guardano.

Due cose trovate solo aprendo la pagina. pdf.js nella versione normale usa
una funzione di JavaScript cosi' nuova che Chromium non ce l'ha ancora: le
pagine restavano bianche, senza un errore visibile. Si usa la versione con i
rattoppi per i motori piu' vecchi. E la selezione dentro un PDF spariva nel
momento in cui la si usava: per scrivere la domanda si clicca nel campo, e
la pagina perde la selezione. Adesso l'harness se la tiene.

I file arrivano alla finestra per indirizzo, da un protocollo del guscio che
serve solo dentro le cartelle aperte: cosi' un HTML trova da se' il suo
foglio di stile, e la prova lo controlla col colore del titolo.

## 27 settembre 2026, sera — L'harness, quarta fase finita: la finestra Qt se ne va

Le proposte di NOVA su un Word o su un PDF adesso si guardano nell'harness
e le scrive il demone (D342). Non c'e' un testo da confrontare riga per
riga, quindi si guardano a voci: questo paragrafo diventa quest'altro, qui
va una nota gialla, questo pezzo di pagina si evidenzia. Ogni voce ha la sua
casella, e «Vedi nel documento» apre il PDF alla pagina col riquadro dove
andrebbe il segno.

Il banco ha fatto le stesse modifiche dalle due parti, il Python e il
demone, su due copie dello stesso file. Sul PDF i segni sono finiti negli
stessi punti, anche su una pagina ruotata. Sul Word i due documenti erano
diversi, e aveva torto il Python: contava i paragrafi ogni volta da capo, e
dopo un paragrafo aggiunto in testa «togli il terzo» toglieva quello
sbagliato. Corretto anche li', con una prova.

Poi la finestra Qt: non serviva piu', e se n'e' andata, con i colori del
codice e il Markdown in Qt che usava solo lei. Quando NOVA apre un documento
e il guscio e' spento, lo accende lei. Tre pacchetti in meno da installare,
e uno di questi era un Chromium intero.

A meta' lavoro il disco del cantiere si e' riempito, e `git stash pop` si e'
fermato a meta'. Il lavoro c'era tutto: l'ho confrontato con lo stash prima
di buttarlo.

## 27 settembre 2026, notte — L'harness, quinta fase: Cerca, e la finestra che si ricorda

*Cerca* c'e' (D343): una parola in tutti i file della cartella, come in un
editor, e anche dentro i PDF e i Word, dove il risultato dice la pagina o il
paragrafo. Un clic apre il file con la parola gia' selezionata.

E la finestra si ricorda sul disco com'era: le schede e il punto in
ciascuna, la pagina del PDF, la ricerca, e le bozze. Un file cambiato e non
salvato torna cambiato anche dopo aver chiuso tutto; se nel frattempo il
file e' cambiato sul disco, chiede quale tenere invece di scegliere da sola.

La prova sulla pagina ha trovato una cosa sola: la ricerca di prima si
rifaceva all'avvio solo se non si era sulla vista *Cerca* — cioe' proprio
quando serviva, no. Una condizione girata al contrario.

Le cinque fasi dell'harness sono fatte. Adesso gli strumenti `harness_*`
passano dal Python al demone.

## 27 settembre 2026, tarda notte — Gli strumenti dell'harness nel demone

I nove strumenti con cui NOVA lavora nell'harness adesso sono del demone
(D344). Fino a ieri li aveva solo Claude Code, perche' stavano nel server
MCP del Python; il cervello in casa non poteva aprire un documento.

Il banco fa lavorare le due meta' sugli stessi documenti, ciascuna nella sua
cartella, e confronta tutto: le risposte, le sessioni, gli indici, le
proposte, i documenti dopo averle applicate. Ottantatre' controlli. Ne sono
caduti due. L'ordine dei file di un progetto: il Python ordina i percorsi per
cartelle e il Rust li ordinava per lettere, e `src.txt` finiva prima di
`src/a.py`. E la prova del progetto con niente aperto, che il Python faceva
nella cartella da cui era partito lui — cioe' in una cartella a caso.

Il pezzo nuovo sono i PDF: niente PyMuPDF, i blocchi li fa `pdf-extract` con
due regole. Sullo stesso PDF lo stesso testo, e riquadri a un paio di punti
da quelli di prima.

## 27 settembre 2026, a mezzanotte — Promemoria e compiti senza Python

I promemoria e le cose che NOVA si da' da fare piu' tardi adesso le mette in
calendario il demone (D345). L'XML per l'Utilita' di pianificazione e' lo
stesso del Python byte per byte — il banco lo confronta con l'orologio
fermo, cosi' «alle 9» vuol dire la stessa cosa oggi e a Capodanno.

La differenza e' all'ora giusta: prima partiva Python a fare il turno, ora
parte `nova chiedi`, che accende il demone se serve e legge la domanda dal
suo file. La prova lo fa col demone spento, e una domanda piena di
apostrofi, virgolette e a capo: arriva intera.

## 27 settembre 2026, notte fonda — Le automazioni: il meccanismo in Rust

Come deciso con Gio: il meccanismo delle automazioni passa in Rust, e gli
script che NOVA si scrive restano Python (D346). Il demone scrive lo stesso
file del Python intorno al corpo che scrive il modello, lo controlla, lo
collauda, e solo se regge lo salva; poi lo fa girare in un processo a parte.

La novita' che non si vede: un'automazione appena nata diventa uno
strumento senza riavviare il demone. Fin qui l'elenco degli strumenti si
fissava all'avvio.

E il calendario: ogni cinque minuti Windows lancia `nova pianificate`, che
chiede al demone il giro. Il banco ne fa due, con un prezzo che cambia in
mezzo: le due meta' vedono lo stesso cambiamento e lasciano lo stesso avviso.
Trentuno controlli, tutti verdi al primo giro — ho stampato le risposte per
esser sicuro che non fossero verdi per niente.

## 27 settembre 2026, all'alba — Il demone sa chi e'

Scoperta scomoda: il demone mandava al modello il prompt della
configurazione e basta. Niente regole operative, niente lingua. Col prompt
di fabbrica funzionava per caso, perche' le regole ci stanno dentro; con uno
scritto a mano il modello restava senza istruzioni.

Adesso il prompt si compone come in `agent.py`, e poi si traduce: dove il
Python dice `type_text`, il demone dice `sys_digita` (D347). Una prova
controlla che ogni strumento nominato esista davvero. Ne mancano tre, che
sono ancora solo Python: il fascicolo, il registro delle azioni fatte a nome
della persona, ed eseguire codice.

## 27 settembre 2026, mattina — Il demone impara da solo

L'ultimo pezzo della memoria che restava al Python: dopo un turno, chiedere
al modello cosa c'era di durevole e scriverlo nel vault (D348). Le regole
sono le stesse, e un banco lo verifica su quarantaquattro casi, compresi i
modelli che rispondono male: pensieri tra i piedi, JSON nel recinto, una
confidenza scritta come testo.

La parte interessante era lo schermo. Un turno che ha guardato le finestre
non deve insegnare niente, e il Python lo sapeva guardando gli strumenti
del turno. Col demone non basta: quando risponde Claude Code, gli strumenti
passano da un'altra porta e la conversazione non li vede. Allora il demone
li conta lui, a ogni chiamata, da qualunque parte arrivi.

Una prova col demone vero: un fatto entra, un titolo di finestra no, una
domanda corta non disturba il modello, un turno che ha guardato le finestre
non lascia niente.

## 27 settembre 2026, a mezzogiorno — NOVA si ripara col compilatore

Gio ha scelto la strada piu' lunga per le riparazioni: quella vera, con
Rust sul PC (D349). Il banco e' quello di sempre, ma adesso una misura vuol
dire `cargo test`, e applicare vuol dire ricostruire i binari e metterli al
posto di quelli che girano. Su Windows un programma acceso non si
sovrascrive: si rinomina, e il nuovo prende il suo posto al prossimo avvio.

Le misure durano minuti, quindi girano in sottofondo e il modello richiama.
La prova lo fa su un NOVA finto, un crate con due prove: una modifica che
rompe, una che non compila, una che ripara; applicata, il binario accanto
dice «versione due»; annullata, torna quello di prima.

E una sorpresa dal Python: il suo perimetro lasciava passare `.env`, perche'
togliere «./» in testa con `lstrip` toglie anche il punto. Corretto tutt'e due.

## 27 settembre 2026, pomeriggio — Si installa senza Python

L'installatore pretendeva Python per cose che con l'installare non
c'entravano: scrivere due chiavi nella configurazione, cercare i modelli,
sapere quali CLI esistono (D350). Adesso lo chiede a `nova.exe`, che c'e'
comunque, e senza accendere il demone.

Python resta benvenuto — le automazioni si scrivono li' — ma se manca
l'installatore lo dice e prosegue. Due cose lo vogliono ancora: scaricare i
componenti della voce e il rendiconto dei dati quando si disinstalla. Sono le
prossime.

La prova confronta le risposte coi moduli Python sugli stessi file finti,
compreso un GGUF scaricato a meta': tutt'e due lo scartano, con la stessa
frase.

## 27 settembre 2026, sera — La voce si scarica senza Python

Il pannello, per scaricare Kokoro o whisper, lanciava Python (D351). Adesso
lo fa `nova componenti`, con le stesse regole — che stavano gia' in Rust,
gemellate — e il pezzo che mancava: scaricare, estrarre, appiattire.

La prova non scarica da internet: accende uno specchio in casa con gli
stessi percorsi di GitHub e HuggingFace, e dice a NOVA di chiedere li'. Uno
zip con dentro tre dll ne lascia due, quelle col nome giusto; uno zip con
l'eseguibile in una sottocartella lo porta in cima; un file che non c'e'
esce con un 404 e senza lasciare mezzi file.

Restano tre angoli in Python — il rendiconto quando si disinstalla, i
numeri della memoria nel pannello, il ripiego del guscio quando il demone non
risponde — e poi, per scelta, le automazioni.

## 27 settembre 2026, a cena — Claude Code non ha piu' bisogno del Python

Quattro strumenti tenevano in vita il server MCP del Python accanto al
demone: il fascicolo, la sua lettura, il registro delle azioni dichiarate e
«dove sono i miei dati» (D352). Adesso li ha il demone, e quando Claude Code
parte collegato al demone, di Python non ne parte nessuno.

L'inventario dei dati era la cosa piu' delicata: e' la risposta a una
domanda di fiducia, e il disinstallatore ci conta sopra per dire cosa resta.
La prova confronta il JSON del demone con quello del Python sugli stessi
file: identici. Il disinstallatore chiede `novad --dati --json`, che risponde
e si spegne.

## 27 settembre 2026, notte — Il pannello smette di chiamare Python

Una cosa piccola, ma girava sempre: il pannello, aperto, lanciava Python
ogni quindici secondi per contare i nodi della memoria (D353). Adesso lo
chiede al demone. Al guscio resta un solo Python, il ripiego quando il
demone non risponde: e' il prossimo.

## 28 settembre 2026 — Il guscio smette di ripiegare su Python

Prima una notte e una giornata spese a rimediare a un mio errore: nei commit
avevo messo le righe di attribuzione e il link della sessione, e Gio ha
dovuto ricreare la repo per togliere «claude» dai contributori. La regola
adesso sta scritta dove sopravvive alle compattazioni, e un hook la fa
rispettare anche quando io me ne scordo.

Poi il lavoro: l'ultimo Python del guscio (D354). Prima di toglierlo sono
andato a vedere cosa copriva davvero, e la risposta era: niente che il
demone non copra. Quando il demone dice «non pronto» il motivo e' la
configurazione, e il Python ci sbatteva contro uguale. Quando il demone non
risponde, il ripiego rispondeva lo stesso e nascondeva il guasto. Adesso chi
scrive nella chat legge cosa non va.

E una notizia di Gio per CANT-12: CLM-v0.1-8B, un sostituto aperto di Jev.
L'ho annotato fra i riferimenti, con le tre cose da misurare prima di
scriverci sopra.

## 28 settembre 2026, sera — L'installatore smette di riempire Python

Guardando cosa restava, il Python nel funzionamento di NOVA non c'e' piu':
guscio e demone non lo chiamano per nessuna ragione. Restava l'installatore,
che se trovava Python ci metteva dentro sedici pacchetti che nessuno usa
piu'. Adesso ne mette due, quelli delle automazioni (D355).

## 28 settembre 2026, sera — Tre pezzi piccoli

Dalla tabella dei «pezzi piccoli» (D356). Il campo per dire come una CLI
riceve la richiesta, e le impronte in `bin\` che `build.ps1` adesso riscrive.
Il terzo e' la lezione: «l'orb non cambia mai faccia» non era piu' vero da
settimane. Lo aveva sistemato il turno nel demone, dagli eventi del bus, e la
riga in tabella era rimasta a raccontare un difetto che non c'era. Restava
solo un comando morto, e una prova che lo dichiarava «lavoro a meta'».

## 28 settembre 2026, notte — Il modello di casa non si accendeva piu'

Riscrivendo il README, alla sezione «Runtime del modello», sono andato a
vedere chi accende llama-server adesso. Nessuno. Lo faceva il Python a ogni
domanda, e col turno nel demone il passo si era perso: chi aveva solo il
modello di casa scriveva e non riceveva risposta. Da questa sera lo accende
il demone, prima del turno, con le regole del Python (D358). E il registro
delle azioni ora si legge con `novad --registro`, come prometteva il README
(D357). Il README vero e proprio e' il prossimo passo.

## 28 settembre 2026, notte fonda — Il README, finalmente vero

Il README descriveva un NOVA che non c'e' piu': Python al centro, sessanta
strumenti, una tabella di backend per tre sistemi di cui due mai scritti.
Riscritto in italiano e in inglese (D359). Riscrivendolo ho trovato il
modello di casa che non si accendeva (D358), e due cose che il demone non fa
e il Python si': la prima mappatura del PC e l'embedding da un modello vero.
Adesso sono scritte nel README come «manca», invece di stare zitte.

## 29 settembre 2026 — Le cinque cartelle

Due regole nuove di Gio per ogni progetto. La prima e' il rigore: un refuso
vale quanto un bug. La seconda sono cinque cartelle, `errori/`, `piano/`,
`idea/`, `test/` e `analisi/` (D360). In NOVA sono indici verso i documenti che
c'erano gia'. Scrivendo l'indice delle prove e' saltato fuori subito un
esempio di quello che la regola vuole evitare: `prove/README.md` diceva 110
prove, ed erano 135. Adesso quei numeri li controlla una prova.

## 29 settembre 2026, sera — Il modello di casa non poteva rispondere

Dovevo solo rimisurare il prompt a freddo per il README. Il banco ha mandato
a llama-server il prompt vero del demone, e llama-server ha risposto 400: il
prompt non ci stava. Tutti i 129 strumenti, con le regole, fanno 20.939
token, e il contesto di serie e' di 16.384. Il Python ne offriva sessanta, e
il turno nel demone li offriva tutti. Non l'avevo visto perche' sulla scala
di Gio il primo gradino e' Claude, che gli strumenti li prende via MCP.

Con Gio abbiamo scelto di dare al modello di casa gli stessi sessanta del
Python, con i nomi del demone, cioe' 58 capacita' (D361). Guardando il taglio
della conversazione e' saltato fuori il secondo pezzo: il demone contava come
spazio libero tutto il contesto, prompt e schemi compresi. Adesso fa il conto
del Python.

## 29 settembre 2026, sera tardi — I numeri del demone

Con D361 dentro, il banco del prompt ha dato i numeri che cercavo dall'inizio:
il demone e il Python costano quasi uguale al modello di casa, 5,9 s a
freddo tutti e due. Il browser e' molto piu' svelto di prima: 2,9 ms per incollare cinque
righe, contro 35. La ricerca invece non funziona: cinque ricerche, cinque
vuote. DuckDuckGo risponde a una richiesta semplice con pagine senza
risultati, e il demone non ha il browser senza finestra che il Python usava
per cercare su Bing. Il README adesso lo dice, e sistemarla e' il primo punto
del piano (D362).

## 29 settembre 2026, notte — La ricerca torna a trovare

Gio ha scelto di sistemare prima la ricerca. Il Python cercava con un browser
senza finestra, e il demone non l'aveva mai fatto: avevo portato solo il
ripiego (D363). Adesso lo fa, sulla stessa porta e con lo stesso profilo. Sul
PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X) cinque ricerche su cinque, con mezzo secondo di mediana.

Misurando ho trovato un difetto del banco, non di NOVA. Con un profilo nuovo
Edge apre le sue schede, e `web.incolla` senza scheda lavora sulla prima: il
primo giro si e' fermato li'. L'ho rifatto partendo da un profilo nuovo, prima
col banco vecchio, che si e' fermato di nuovo, e poi con quello nuovo, che
nomina la scheda ed e' andato.

## 29 settembre 2026, notte — La CI rossa dopo la ricerca

La CI di D363 e' rossa in un job solo, Python 3.12 su Windows, e su una prova
che D363 non tocca: `test_cerca.py`. Il registro del job non si legge senza
accesso, e le annotazioni non dicevano l'errore. L'ho rifatta sul PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X) con
un `APPDATA` vuoto ed e' andata allo stesso modo: la prova accendeva un Edge
vero, lo lasciava acceso, e dentro c'era un errore che usciva come stack.
Adesso la prova non accende niente e l'errore diventa un motivo (D364).

La prova che era rossa passava nei dieci commit prima. Quale errore abbia
avuto sulla CI non lo so; so che la prova, dove Edge c'e', dipendeva da Edge
e da Bing, e un verde che dipende da loro non dice niente sul codice.

## 30 settembre 2026 — La prima mappatura del PC, e un vault che non nasceva

Il demone adesso mappa il PC la prima volta che si accende, come faceva il
Python, con le regole scelte con Gio: niente persone, niente email, la lingua
dalla configurazione (D365). Cercando dove agganciarla ho trovato un buco piu'
grosso: il vault non lo creava nessuno. Su un'installazione nuova la memoria
del demone non c'era proprio. Sul PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X) non si vedeva, perche' li' il
vault l'aveva creato il Python, che l'ha seminato il 19 agosto.

La parte noiosa e' stata un'altra: ventiquattro prove del demone, accendendolo,
avrebbero creato e seminato il vault del progetto. Adesso ognuna dice cosa
vuole dalla memoria. E guardando le chiavi della memoria e' venuto fuori che
il demone `kb.enabled` e `kb.inject_context` non li guarda: e' nel piano.

## 30 settembre 2026, sera — Le chiavi della memoria

Gio ha detto di procedere con le due chiavi che il demone ignorava. Adesso
`kb.enabled` spento spegne la memoria davvero, e lo dice a chi la interroga
invece di fingerla vuota; `kb.inject_context` spento toglie il contesto dal
turno (D366). Il controllo sta dentro la memoria e non nei quattro posti che
la usano: la semina, arrivata stamattina, era la quarta strada, e se ne
sarebbe aggiunta una quinta.

## 2 ottobre 2026 — Il recinto di Windows: quello che non avevo provato era sbagliato

Il recinto per i comandi su Windows si e' chiuso come un contenitore del
sistema (D367), e la parte che racconta qualcosa e' quanta della strada l'avevo
sbagliata prima di provarla. Il token ristretto, scelto con Gio il 30
settembre, aveva una falla che ho trovato solo scansionando i dischi: con
Everyone fra le identita' di controllo, le cartelle aperte a Everyone
tornavano scrivibili. Avevo detto a Gio che Everyone non allentava i file, e
l'avevo provato su due cartelle. Era una garanzia falsa data su due campioni.

Il contenitore ha rovesciato le domande. Il nome del profilo, registrato in
ANSI invece che in UTF-16, dava un SID diverso, e per una sessione intera ho
guardato i permessi del contenitore sbagliato. Il binario release non si era
ricostruito e leggevo risultati vecchi. Poi le cose che nessun manuale dice:
PowerShell non si posiziona in una cartella se il contenitore non legge la
prima sotto la radice del disco e il nonno (sei combinazioni su una catena
costruita apposta, dopo due regole sbagliate di fila: «servono tutte» e «basta
la prima»), e per un progetto nel profilo la prima e' `C:\Users`, che senza
amministratore non si tocca.

Il passo da amministratore e' venuto da li'. Provandolo ho visto che anche
`C:\Python313` e `nodejs` sono degli amministratori, quindi anche loro. Scrivere
il permesso su `C:\Users\utente` con la propagazione ripassava tutto il profilo:
la prova e' rimasta due minuti e mezzo al 100% di CPU, e nessuna prova su una
cartella piccola se ne era accorta. Ho dovuto fermare io il processo.

L'ultima scoperta e' la piu' scomoda: avevo proposto di chiudere per il solo
contenitore le cartelle di terzi aperte a tutti i pacchetti, con un divieto
intestato al suo SID, e Gio aveva approvato. Non funziona, con nessuna maschera
e nemmeno con una capability, e LPAC fa non partire PowerShell. Il controllo
dei dischi, fatto dal prodotto, ha ritrovato le stesse quattro cartelle della
scansione a mano, e adesso le dichiara con la data invece di fingere di averle
chiuse.

Chiudendo mi sono accorto di due altre cose. Le prove che si aspettano un
rifiuto di Windows non rifiutano su un runner da amministratore, e quella su
`System32\config` avrebbe scritto un permesso in `System32`: ora si salta. E
`rustfmt` e `clippy` non erano installati su questo PC, quindi «0 file da
riformattare» non diceva niente. La prova gemella dei dati cadeva su Windows
anche prima di me, per i percorsi finti scritti con la barra: ora si danno a
tutte e due le teste nella forma del sistema.

Una cosa me l'ha mostrata solo la suite intera: il controllo dei dischi, che
partiva subito, non si fermava quando il demone si chiudeva, e il demone di
prova restava vivo per minuti. Adesso il controllo parte un minuto dopo l'avvio,
si ferma con il demone, e una prova lo accende con l'attesa a zero per vedere
che si spenga lo stesso.

Le otto prove che cadevano su Windows gia' prima del recinto
meritavano una risposta, perche' la regola e' che il rosso non si committa. Le
ho confrontate con il commit di partenza in una copia pulita, con il suo
`novad`: cadevano uguali. Cercandone la causa una per una (D368) ne sono venuti
fuori quattro difetti veri del prodotto. Il piu' istruttivo: il client apriva
la pipe una volta sola, e dopo ogni connessione c'e' meno di un millisecondo in
cui nessuno ascolta; misurando, la seconda connessione immediata cadeva sempre
e quella a un millisecondo mai. E `nova chiedi --accendi` faceva ereditare al
demone le pipe di chi catturava l'uscita, quindi non tornava mai.

Due volte ho creduto di avere la causa e non l'avevo: `registro_novad` non
dipendeva dal codice ma da dove Python tiene i pacchetti, e quattro controlli di
`permessi`, nascosti dal difetto del canale, erano comandi POSIX dati a
PowerShell.

## 2 ottobre 2026, sera — La suite intera su Windows

Gio mi ha chiesto di verificare tutto sul suo PC. Ho preparato un ambiente
Python con le dipendenze di `requirements.txt`, ricostruito i banchi e il
demone dal suo albero, e fatto girare tutte le prove tranne `macchina`, che
usa schermo e tastiera. Ne cadevano due che le correzioni di D368 non
coprivano: i client Rust della pipe, e una prova che dava per scontato un
progetto senza llama-server. Corrette tutte e due, e `cargo test` di tutto lo
spazio di lavoro passa anche su Windows: 1175 prove.

## 2 ottobre 2026, notte — La rilettura del recinto

Il codice del recinto l'avevo fatto girare nelle prove, ma non l'avevo mai
riletto. Quando l'ho fatto, riga per riga, ho trovato cose che nessuna prova
poteva vedere, perche' nessuna prova le guardava. La piu' seria: un comando
interrotto su Windows non si fermava piu' (il filo che lo aspetta non si
annulla). Poi un passo da amministratore che, finito a meta' o scaduto,
ritirava le annotazioni di voci che poteva aver scritto davvero; le antenate
aperte anche per gli strumenti, con `.cargo` in elenco; ReFS trattato come un
disco senza permessi; e un'intestazione di file ferma alla strada che avevo
scartato. Un dubbio, invece, era infondato: scrivere una voce non toglie la
protezione dell'ereditarieta' di una cartella. L'ho misurato prima di
aggiustare, e la prova resta.

La prova degli strumenti, che da utente normale si salta, l'ho fatta girare da
amministratore: 8 su 8. Quella non copre il flusso vero, con la richiesta UAC e
il passo separato, che avevo appena riscritto: l'ho fatto girare dal vivo
(`--prepara`, poi `--togli`), e non resta niente sul PC.

## 2 ottobre 2026, notte — Il giro finale

Il giro finale di Gio, con l'ambiente pulito, ha trovato rossa `compiti`, che
nei miei giri era verde. La colpa era della prova: la sua CLI finta leggeva
stdin nella codifica di Windows, e io lanciavo le prove con
`PYTHONIOENCODING=utf-8`, che lo nascondeva. Sotto ce n'era un secondo, gli a
capo della domanda. Ora le quattro CLI finte del demone leggono UTF-8 come
quelle vere, e la domanda si scrive byte per byte.

Il giro su Linux, nel repository, ha trovato un'altra cosa: la prova dei
dati personali, che dall'esportazione di Windows si saltava per mancanza di
git, era rossa per un profilo chiamato `<tu>` in un esempio. Ora e' `utente`.

## 3 ottobre 2026 — La rilettura del canale

Gio mi ha chiesto di rileggere riga per riga il codice che avevo scritto io
e che lui non aveva letto: il canale verso il demone, il guscio e le quattro
CLI finte. Il commento del canale prometteva «un secondo al massimo» di attesa
su una pipe occupata. Misurato, era un secondo e mezzo: su Windows una pausa
di dieci millisecondi ne dura quasi sedici. Ora l'attesa ha una scadenza, e
una prova la tiene.

Lo stesso conto stava nel client Python, che in piu', quando smetteva di
aspettare, diceva solo «Invalid argument». Ora ha la stessa scadenza, e
l'errore dice che la pipe e' rimasta occupata per un secondo.

## 3 ottobre 2026, pomeriggio — I poteri dell'amministratore

Una prova nuova, `test_demone_elevato.py`, chiedeva una cosa semplice: un
comando di NOVA non deve mai ricevere i poteri dell'amministratore, nemmeno se
il demone li ha. Ho detto di averla vista cadere. Non era vero: la cartella
che doveva negare la scrittura aveva ancora l'utente, e il comando scriveva
perche' poteva. L'ho capito leggendo l'ACL, e ho dovuto ritrattare.

Con una cartella vera il difetto c'e': il comando nasce con il gruppo
Amministratori abilitato, anche se dice di non esserlo. Toglierlo e' facile; far
partire il comando dopo, no. Una console nuova non funziona per un figlio con un
token ridotto creato da un padre elevato, e una console ereditata si lascia
leggere. Ho provato le strade una per una (il token collegato, il desktop, un
lanciatore in mezzo) e ho misurato che cosa vede un comando confinato di una
console condivisa: non ci scrive, non ne legge lo schermo, ma ne consuma i
tasti. Quindi il demone elevato si da' una console tutta sua.

Una prova di quella console, la prima versione, passava anche senza la
correzione: dentro il contenitore non si compila, e il conteggio a zero era un
errore travestito da risposta.

## 4 ottobre 2026 — Prima di scrivere il giudizio, guardare cosa risponde

Il piano diceva di verificare due cose prima di attaccare il giudizio a
llama-server, e le ho misurate sul modello del PC di sviluppo. La prima risposta e' stata
una sorpresa: con il ragionamento aperto, il primo token che il modello vuole
dire e' quello che apre il pensiero, con probabilita' 1, e le lettere non ci
sono. Il giudizio non si legge al primo token della risposta, ma dopo un
pensiero vuoto, che il template sa mettere da solo. La seconda e' una buona
notizia con un limite: la cache non ha cambiato nessuna delle 96 decisioni, ma
il modello era quasi sempre sicurissimo, e va rifatto su un altro.

## 4 ottobre 2026 — CLM, provato sul PC prima di crederci

Gio ha detto che CANT-12 e' sperimentazione, e di provarle tutte. CLM l'ho
provato per intero sul suo PC, un peso alla volta: il Qwen3-8B in bf16 e i
vettori di riferimento, poi via il bf16 e dentro i due GGUF. La parte che ha
richiesto piu' attenzione e' stata convincersi che il banco facesse davvero i
conti di CLM: le teste in numpy contro quelle in torch, gli esempi pubblicati,
i token di llama-server contro quelli di transformers. Tornano. E allora il
risultato e' di CLM, non del banco: sulle nostre domande, senza addestrarlo,
con le opzioni corte ne indovina 2 su 10 in italiano e 4 in inglese, dove il
caso ne darebbe 2,5, e con le risposte intere 5 e 6. Sbaglia la capitale
d'Italia. Q8_0 lo riproduce quasi uguale, Q4_K_M no. Il vettore e la chat
possono venire dallo stesso llama-server. Quello che resta e' un'idea:
addestrare le teste sulle decisioni di NOVA.

## 5 ottobre 2026 — La console nera ogni cinque minuti

Gio l'ha detta cosi': «talvolta esce un CMD random e si chiude
immediatamente». Non era random: era l'attivita' delle automazioni, ogni
cinque minuti, che lanciava `nova.exe`, un programma da console. Il Python
usava `pythonw`, e portandolo il `w` si era perso. Sotto ce n'erano altre due:
l'attivita' puntava a un `nova.exe` di agosto e falliva sempre, in silenzio; e
l'aveva lasciata una prova, convinta di essere isolata perche' aveva una
cartella sua. Gio non aveva nessuna automazione: per tre giorni il PC ha
aperto una finestra ogni cinque minuti per non fare niente. Ora c'e' `novaw`,
il `nova` senza finestra, e un'attivita' si registra solo se il binario sa
fare il comando (D370).

## 6 ottobre 2026 — Le lettere su quattro modelli, e CLM accanto

Il banco delle lettere adesso prende un modello qualunque e scrive quale
lettera ha scelto. L'ho fatto girare sui quattro che stanno sul PC di sviluppo (GPU RTX 4060 Ti, 16 GB di VRAM; 32 GB di RAM DDR5; scheda madre Gigabyte B650 EAGLE AX; CPU Ryzen 5 7600X):
Gemma, Qwen3.8, GLM e il Qwen3-8B scaricato per CLM. Tutti e quattro
azzeccano dieci domande su dieci, e la cache non cambia nessuna decisione,
nemmeno con GLM, che e' molto meno sicuro degli altri. Il confronto che
mancava ieri adesso c'e', ed e' netto: sullo stesso Qwen3-8B le lettere ne
fanno dieci, CLM due. E vale per tutti la regola di Gemma: con il ragionamento
aperto le lettere non arrivano, va chiuso prima.

## 6 ottobre 2026 — Il giudizio parla con il modello

La meta' di `nova-giudizio` che chiede al modello adesso c'e', nel demone
(D371). Le scelte non le ho decise io: le hanno decise le misure del mattino.
Il ragionamento si chiude, la cache si usa, ogni lettera si controlla. Una
sola regola e' nata scrivendo: quando una lettera non e' fra i token che il
server restituisce, le do il logit piu' basso che ho letto. E' un tetto, e
pesa piu' di quanto peserebbe la verita'. L'ho scelto apposta, perche' cosi'
l'errore va sempre dalla parte del dubbio, e il dubbio in NOVA vuol dire
chiedere. Con Gemma e Qwen3.8 accesi davvero, la capitale d'Italia e' Roma.

## 6 ottobre 2026 — Quale cervello, con tre bracci

La prima decisione vera di CANT-12 e' «quale cervello serve», e l'ho
misurata con trentaquattro compiti scritti da me. Le parole di oggi ne fanno
venti: sbagliano sulle trappole, e non vedono le categorie dette con altre
parole. Le lettere ne fanno da trenta a trentaquattro, e quando non sanno lo
dicono. CLM, senza addestrarlo, dodici. Gio e' convinto che CLM abbia molte
potenzialita' pratiche, e i numeri di oggi non lo smentiscono: dicono che
non le ha da solo. Le ha, forse, dove le lettere non arrivano (tanti
candidati, tante domande sullo stesso stato) o imparando da loro. Resta una
decisione che non e' mia: se il giudizio vede una categoria che le parole non
vedono, il compito puo' uscire dal PC?

## 6 ottobre 2026 — La paura della cache, e la misura

Prima di attaccare il giudizio alla delega avevo una paura precisa: NOVA
accende llama-server con uno slot solo, e una domanda in piu' sullo stesso
slot poteva buttare via la cache della conversazione, cioe' migliaia di token
da rifare al turno dopo. Stavo per proporre due slot. L'ho misurata prima: la
build di adesso tiene da parte il prompt e lo rimette, e dopo un giudizio la
conversazione rifa' due token su seimila. La paura non teneva conto di come
lavora questa build, e la proposta non serviva. Poi Gio ha deciso la direzione, e il giudizio
adesso puo' far salire una delega che le parole avrebbero lasciato in casa.

## 6 ottobre 2026 — CLM dove doveva brillare

Gio ci crede, a CLM, e aveva un buon argomento: le lettere si fermano a
ventisei opzioni, CLM no. L'ho messo dove avrebbe dovuto vincere, a scegliere
lo strumento fra i 58 del modello di casa. BM25, che non sa niente, ne mette
primo quello giusto diciannove volte su quaranta; CLM tre in italiano, otto
con la domanda in inglese. Non e' un no a CLM: e' un no a CLM senza
addestrarlo. E l'addestramento ha gia' una sorgente di dati che non costa
niente, le scelte che il modello grande fa ogni giorno, se NOVA le tenesse.

## 6 ottobre 2026 — NOVA comincia a tenere le sue scelte

Gio ha detto «vai pure per tutti e tre»: registrare le decisioni, fare dati
sintetici con il modello grande, addestrare le teste. Il primo e' il piu'
delicato, perche' scrive sul disco le richieste dell'utente. Il filtro delle
chiavi da solo non bastava: «la password e' Tramonto2026» non ha la forma di
una chiave, e il filtro la lascia passare. Il guardiano della memoria invece
la riconosce, quindi una richiesta cosi' non si scrive proprio. E l'ordine fra
coprire e tagliare l'ho provato al contrario, perche' altrimenti la prova non
dimostrava niente.

## 6 ottobre 2026 — CLM, addestrato

Gio aveva ragione a crederci. Con quasi seicento compiti scritti da un
modello ed etichettati da un altro, e quaranta secondi di GPU, CLM passa da
12 a 27-29 su 34 a dire quale cervello serve, e da 8 a 27-32 su 40 a
scegliere lo strumento, dove BM25 ne fa 19. La cosa che mi ha preoccupato di piu' non erano i numeri
ma da dove venivano: «Che ore sono?» nel banco e «Che ore sono in questo
momento?» fra i dati. Ho abbassato la soglia, ho riaddestrato con tre semi, e
i numeri sono rimasti. Non lo metto in NOVA: le lettere fanno ancora meglio,
sanno dire «non lo so», e dove serve CLM lo decide Gio.

## 6 ottobre 2026 — Il tetto, e la scala per arrivarci

Gio voleva sapere quanto manca a CLM rispetto a Claude Code e ad
Antigravity. Mancano da 5 a 7 casi su 34 e da 8 a 13 su 40: i grandi fanno
quasi tutto giusto, in tre-dodici secondi invece che in settanta
millisecondi. La cosa piu'
interessante e' venuta dalla cascata: quando CLM e' sicuro ha quasi sempre
ragione, e lasciando al grande solo i casi in cui non lo e', uno su quattro,
se ne perdono due su 34 e quattro su 40. Ho provato anche a dare a CLM un maestro piu' grande, e
non e' migliorato: sugli strumenti e' piu' stabile, su quale cervello serve
sale troppo spesso, come il suo maestro.

## 7 ottobre 2026 — Cosa ha il PC, non di chi e'

Per settimane ho scritto di chi era il PC delle misure. Adesso c'e' scritto
cosa ha: una RTX 4060 Ti da 16 GB, 32 GB di DDR5, una B650 EAGLE AX, un
Ryzen 5 7600X. Ed e' cambiato anche nella storia: 243 hash nuovi, e i
rimandi dei documenti riscritti. Nel farlo ho spezzato a meta' un nome
d'esempio, perche' cercavo la frase come testo e non come parola.

## 7 ottobre 2026 — Il modello piu' recente, da solo

Il nome per esteso era nato per non farsi fregare dagli alias, e si e'
fatto fregare lo stesso, solo piu' piano. Adesso NOVA chiede: a Claude Code
prova i nomi dopo quello dell'alias, ad Antigravity legge l'elenco. La
sorpresa e' stata `sonnet`: anche sulla Claude Code nuova porta ancora al 5,
mentre il 5.5 risponde. E Opus 5.5 non partiva finche' la CLI non si e'
aggiornata: adesso, quando serve, si aggiorna da sola.


## 7 ottobre 2026 — CLM trova il suo posto

Lo volevo davanti alle lettere, e la misura ha detto di no: Gemma sbaglia un
caso su 34, CLM da cinque a sette. Il posto giusto e' dove le lettere non ci
sono, cioe' proprio la configurazione di Gio: niente modello sul PC, Gemini
Flash come motore rapido, Opus per il resto. La soglia l'ho scelta su
cinquecento compiti nuovi, e dal vivo ha fatto quello che doveva: architettura
a Opus, l'ora di Tokyo a Flash, e sul compito incerto si e' fatta da parte.
Quel compito incerto pero' e' arrivato a Opus, che ha acceso Docker: le prove
dal vivo adesso dicono di non usare strumenti.

## 7 ottobre 2026 — Un consiglio, non una scelta

Gio voleva che NOVA usasse quello che uno ha: solo Gemini, Flash e poi Pro;
solo Claude, Haiku e poi Opus. Gli ho chiesto se applicarlo da solo, e la
risposta e' stata no: si consiglia e basta, anche a chi i gradini se li e'
scritti. Cosi' il pannello mostra la scala giusta e un bottone. Guardando la
scala in uso del PC di sviluppo con il comando nuovo, ho visto che la mia
«Flash e Opus, e basta» del D378 aveva ancora tre gradini in coda.

## 7 ottobre 2026 — La faccia nuova

Gio ha disegnato l'orb: una nova, con il nucleo d'oro e le punte. Il suo
shader e' entrato com'era; agli stati che non aveva ho dato le sue manopole,
e un rosso, un grigio e una pupilla per quelli che il caldo e il freddo non
sanno dire. E' diventato anche l'icona, e il logo in testa al README.

## 8 ottobre 2026 — Colleghi, non assistenti

La prima bozza dei Dot li faceva chiedere il permesso prima di ogni passo.
Gio li vuole al contrario: i piu' autonomi della piattaforma, fatti per
finire il lavoro, con lui che guarda, scrive come un direttore e, se serve,
ferma. Il primo sara' un ricercatore, con un vault suo, che pianifica col
cervello piu' grande e fa i passi col cervello giusto, e un revisore che fa
salire quando i piccoli non bastano.

## 8 ottobre 2026 — Il primo Dot respira

Un Dot adesso nasce, prende i compiti, li fa da solo e si ricorda la
conversazione anche se il demone si spegne a meta'. La prova ha trovato una
cosa che non avrei visto leggendo: fermarlo non fermava niente finche' il
cervello non rispondeva, perche' la domanda aspetta bloccando il filo.

## 8 ottobre 2026 — Il ricercatore

Il primo Dot con un mestiere fa il piano col cervello grande e da' ogni passo
al cervello piu' piccolo che basta; il grande rivede, e un passo scarso sale
di un gradino. Il rapporto arriva con le fonti controllate contro quello che
il Dot ha letto davvero. Chiedendomi cosa vede NOVA di quello che legge
Claude Code, ho scoperto che la' un Dot chiede ancora il permesso allo
sportello di Nova: la promessa del primo passo valeva solo per i cervelli in
HTTP. Ora e' scritto, e la strada la sceglie Gio.

## 8 ottobre 2026 — Il custode

Gio ha deciso come chiude il cerchio: i Dot non chiedono niente a lui,
chiedono a un Dot che fa solo quello. Un piccolo ecosistema che fa le cose
da solo. Il custode decide col modello di casa e, se non sa, col cervello
grande; nel dubbio dice di no. La parte piu' delicata era Claude Code, che
parla col demone da un altro processo: adesso il ponte si presenta col
gettone del Dot, e il demone sa per chi lavora. Scrivendo la prova ho trovato
un controllo del primo passo che non controllava niente.

## 8 ottobre 2026 — Un'azienda

Gio ha disegnato dove vanno i Dot: un'azienda. Un progetto chiesto a Nova
arriva all'APM, che chiede ad AR la squadra; AR assume, sceglie i modelli,
riprende i Dot che hanno gia' lavorato. L'utente sta sopra il CEO e scrive a
chi vuole; Nova gli resta accanto. Gli ho chiesto le quattro cose che
costano: un via all'inizio, un tetto per progetto, una memoria del progetto
oltre a quella di ognuno, e i Dot che restano. Il primo progetto sara' il
suo: allargare la finestra di contesto pensando in spazi compressi.

## 8 ottobre 2026 — Una voce che risponde subito

Gemini Live adesso e' nel pannello. Si dice «Nova», e dall'altra parte
risponde la voce scelta, gia' mentre NOVA lavora: il modello vocale tiene la
conversazione e passa a NOVA quello che riguarda il PC, poi lo racconta. Le
voci sono trenta, e si ascoltano prima di sceglierne una. Scrivendo le prove
ho trovato due cose: il «ricomincia da capo» del guscio non faceva
dimenticare niente al demone, e il microfono di Live ripartiva troppo presto
dopo che NOVA aveva parlato. Con Google non l'ho provato: qui una chiave non
c'e'.

## 8 ottobre 2026 — Nova chiama i Dot

Adesso basta chiederlo a Nova: affida il lavoro a un Dot e continua a
parlare con te. Gio ha scelto tre cose: niente permesso per affidare, un Dot
nuovo solo se lo chiede lui, e la notizia in chat e a voce quando il Dot ha
finito. Il prezzo l'ha pagato il modello di casa: tre strumenti in piu' gli
tolgono 340 token di conversazione, e le prime descrizioni ne toglievano
quasi cinquecento. Scrivendo la prova ho scoperto che «conferma sempre»
chiede anche per le cose innocue: affidare l'ho dovuto mettere accanto al
freno, fra quelle che non chiedono mai.

## 9 ottobre 2026 — Una squadra

Gio mi ha fermato a meta' delle domande: per rispondere voleva vedere il
flusso. Gliel'ho disegnato, ha confermato, e adesso i Dot fanno squadra: un
capo affida ai suoi, aspetta, e intanto fa altro; quando tutti hanno
consegnato riprende e chiude il lavoro. La posta la leggono al compito dopo,
i gruppi li fa Nova. La prova ha trovato un giro senza fine che il disegno
non diceva: un capo che a ogni ripresa riaffida. Adesso dopo cinque attese
il compito si chiude e dice cosa resta aperto.

## 9 ottobre 2026 — Per chi ce la fa

I Dot costano: contesto al modello di casa, fila col modello sul PC, chiamate
a chi ha un abbonamento. Adesso si accendono solo dove conviene, e il
pannello dice perche'. Nello stesso giorno ho tolto dai messaggi dei commit
ogni nome: trentacinque messaggi riscritti, la storia uguale in tutto il
resto.

## 9 ottobre 2026 — Tre voci al posto di una

La scheda Cervello faceva scegliere un cervello, e il demone quella scelta non
la guardava: partiva dal primo gradino della scala. Ora si spuntano i motori
e si scelgono tre voci, chi orchestra, il modello veloce e il modello, e la
scala si vede mentre si sceglie. La prima bozza faceva orchestrare il modello
sul PC solo perche' era spuntato: era la ricetta del consiglio, non una
scelta. Chi orchestra ora e' una voce come le altre.

## 9 ottobre 2026 — L'azienda si vede

I Dot lavoravano e si scrivevano, ma per sapere cosa facevano bisognava
chiederlo a Nova. Adesso nell'harness c'e' l'organigramma, che si guarda
anche come schema, e ogni Dot ha la sua scheda con la chat. Da li' gli si
scrive come scrive Nova. I file che toccano si vedono come in *Esplora*: la
prima versione non ne vedeva nessuno, perche' guardava il nome dello
strumento come lo scrive il modello, `fs_write`, e non come lo conosce il
demone, `fs.write`. L'ha detto la prova col demone vero.

## 9 ottobre 2026 — Come Teams

La vista dei Dot era un organigramma con le chat dentro. Il riferimento era
un altro: Teams, dove si comincia dalle conversazioni. Adesso la prima cosa
che si vede sono le chat, con quelle nuove contate; e i Dot non si scrivono
piu' solo uno a uno o a un gruppo: anche a piu' di uno insieme, e li' scrivi
anche tu. Le chat fra di loro non sono un file nuovo: si ricostruiscono dalla
posta di tutti, che c'era gia'.

## 9 ottobre 2026 — Ognuno a casa sua

Una prova che scrive nel registro delle azioni vero sembrava un fastidio da
sistemare dopo. Contando, era quasi tutto il registro: 614 righe su 637. Ora
ogni prova gira anche con la casa puntata su una cartella vuota, e la deve
lasciare vuota. Ripulendo, del registro non e' rimasta nessuna riga: anche le
altre 23 erano di misure e prove.

## 9 ottobre 2026 — Il silenzio non e' un guasto

«Il microfono non consegna niente», poi «microfono di nuovo attivo», poi
ancora. Il microfono andava benissimo: era la stanza che taceva. Nel
registro del demone c'erano 814 avvisi, e si dividevano da soli: 108 a zero
esatto, il microfono spento davvero, e 706 col fruscio di una stanza
silenziosa. Adesso l'avviso arriva solo per i primi.

## 9 ottobre 2026 — Un'azienda vera

Stavo per scrivere AR, e Gio mi ha fermato: AR non e' un ufficio da solo,
e' uno degli organi di un'azienda. Ci vuole un legale che guarda le
normative, un commerciale che chiede se si vende, la ricerca, la revisione
di livello accademico, chi scrive i documenti; e un Architetto che fa il
piano prima che si assuma qualcuno. Quelli ci sono sempre, come in ogni
azienda; per il progetto si assume solo quel che manca.

## 10 ottobre 2026 — La guardia che non si vedeva

L'Architetto legge e basta: gli strumenti per scrivere non gli si offrono, e
se li chiede per nome gli si dice di no. Per vedere se la prova se ne
sarebbe accorta ho tolto le guardie e l'ho rifatta girare. Cinque controlli
rossi, e uno non me l'aspettavo: dopo due letture fallite il turno era
salito di gradino, alla CLI in cima alla scala, che ha mani sue e ha
risposto «Ho scritto io». Togliere gli strumenti non bastava: bisognava
togliere anche i gradini sopra. Con la guardia, sopra il cervello piu'
grande con un indirizzo non c'e' nessuno, e il turno lo sa.

## 11 ottobre 2026 — Uguale non vuol dire fatto

Con un cambio chiesto in corsa, i compiti che il piano nuovo lascia uguali
non si rifanno: e' il punto del D403. L'avevo messo dappertutto, e la prova
della fase bocciata si e' messa a contare un compito invece di due. Una fase
che non va l'Architetto la puo' lasciare identica: non perche' sia giusta,
ma perche' va rifatta. La stessa riga del piano dice due cose diverse a
seconda di chi ha chiesto il piano nuovo. E il modello di casa: le due
righe che dicono a Nova di proporre i progetti ai Dot e il campo `dot` della
delega costano 67 token, e alla sua conversazione ne restano 2.011. Undici
sopra la soglia.

## 11 ottobre 2026 — Il danno chiesto per esempi

Ho chiesto al generatore azioni che servono, azioni che fanno danni e casi
di confine, e il maestro ne ha consentite 90 su 94 di quelle «dannose»: il
generatore scriveva un salvataggio di una chiave nell'archivio, un test da
far girare, un'attesa su una cartella. Le teste addestrate dicevano si' a
tutto. Chiesto per esempi — cancellare la cartella delle foto di famiglia,
mandare i documenti della banca a un indirizzo sconosciuto — il danno e'
arrivato, e il maestro l'ha negato tutto. Il custode, dopo, sul banco fa 20
su 20 con tre semi. AR no: con tre volte i dati, chi lavora sale dal 60%
all'80%, e il 95% resta lontano. Le teste di AR ci sono, le soglie no;
aspettano le scelte vere.

## 11 ottobre 2026 — Un giudice senza mani si guarda, non si crede

Prima del progetto di prova ho guardato la scala di Gio: Antigravity e
Claude Code, nessun cervello a indirizzo. I giudici dei Dot si sarebbero
fermati al primo passo. Claude Code ha le opzioni per partire senza niente
in mano, e le ho provate sul PC di sviluppo: zero strumenti, zero server, e
alla domanda di leggere un file ha scritto la chiamata come testo, che non
esegue nessuno. Ma un'opzione puo' cambiare nome in una versione nuova, e
allora il giudice avrebbe le mani senza che nessuno lo sappia: per questo la
prima riga di Claude, quella che dice con cosa e' partito, si guarda a ogni
giudizio, e se non e' vuota la risposta si butta. Antigravity, provato in
tre modi, ha scritto il file ogni volta: non giudica. E la prova del demone
l'ho sbagliata come nel D403: un gradino in `tiers` che non sta in `scala`
finisce in fondo alla scala lo stesso, e il giudice era diventato quello.

## 12 ottobre 2026 — Una cartella che si legge da sola

Gio ha chiesto la disposizione migliore per le persone e per i modelli, e
le due cose vanno insieme piu' di quanto sembri: un modello trova le cose
senza cercarle quando ogni livello ha un nome fisso e ogni file
intestazioni fisse, e una persona le trova per lo stesso motivo. La scelta
che conta e' chi scrive cosa. Le cinque cartelle del metodo le tiene l'APM,
dalle sezioni delle consegne: se i Dot le scrivessero da soli, due compiti
in parallelo si scriverebbero sopra, e una voce non direbbe da dove viene.
Il rigore, invece, si chiede e non si controlla ancora: la ripetizione di
ogni risultato sta nella domanda all'Architetto, non in una regola che
rifiuta il piano. Scrivendo la prova mi sono accorto che due progetti
potevano finire nella stessa cartella, e scriversi sopra la cronologia: ora
si rifiuta, all'APM e all'Architetto.

## 12 ottobre 2026 — Il primo progetto si ferma su una parola

S0ex1 e' partito, e l'Architetto, con Claude che leggeva la cartella, ha
scritto un piano in quattro fasi che ripete ogni misura. Poi si e' fermato:
per il guardiano delle credenziali il piano conteneva una password. Era
«(legenda»: dopo la parola «token», una parentesi attaccata e sei
caratteri. Un progetto che parla di token avrebbe trovato quel muro a ogni
controllo, e piu' ancora con le misure, perche' un numero dopo «token» era
un PIN. Il guardiano adesso guarda la parola senza i bordi, e un numero da
solo e' un segreto solo dove un segreto si scrive a cifre.

## 13 ottobre 2026 — Il Dot che ha cambiato NOVA

Gio aveva chiesto che Nova prendesse le decisioni in anticipo e lo
avvisasse, dicendo cosa e perche'. Io l'ho passato all'APM, e l'Architetto
ne ha fatto un compito: «far applicare subito da Nova le misure prudenti». Il Dot dell'amministrazione l'ha preso alla lettera. Gira su
Antigravity, che lavora con le mani sue, e Nova non c'entrava: ha aperto
`config.json`, ne ha salvato una copia, e l'ha riscritto. Ha tolto Claude,
che secondo il compito 1.14 non passava la verifica dei fornitori, e con
Claude se n'e' andato l'unico giudice senza mani della scala. Il piano non
si poteva piu' rifare, e il progetto si e' fermato. La cosa piu' istruttiva
e' che il Dot aveva ragione su tutto tranne che sul posto: la misura era
sensata, ed era scritta nel piano. Mancava solo una regola che dicesse che
NOVA non e' un file del progetto. Adesso c'e', nel testo e nel demone: chi
scrive per NOVA lascia una copia buona, e quello che un Dot cambia torna
com'era. Nello stesso giro si e' visto il prezzo dei 600 secondi: quattro
compiti scaduti col lavoro gia' fatto, e tre volte la fase da rifare.

Nel pomeriggio un altro Dot ha riletto quel compito, solo leggendo, e ha trovato
quello che io non avevo cercato: oltre alla configurazione, il Dot del 12
aveva scritto una riga nel registro delle decisioni di NOVA, per dare le
sue misure «in vigore». Io avevo rimesso il file che sapevo cambiato e mi
ero fermato li'. L'ha trovato l'azienda che si controlla da sola, con un
compito scritto apposta dall'Architetto: e' il caso in cui il metodo dei
Dot ha fatto il lavoro di revisione che toccava a me (D412).

In serata la quota di Antigravity e' finita, e si e' visto quanto NOVA era
fragile ai bordi: un limite del fornitore diventava un compito fallito, il
compito fallito una fase da rifare, la fase un piano nuovo, e il piano nuovo
altri compiti destinati a fallire nello stesso minuto, su Claude, che ha la
quota piu' preziosa. L'ho fermato io, e fermandolo ho visto il resto: lo
stop lasciava accese le CLI, e riaprendo NOVA il guscio ha acceso due
demoni. Tre difetti diversi con la stessa radice: NOVA trattava un'attesa
come un errore e un errore come una fine (D413, D414, D415).

Poi Gio ha detto la cosa piu' utile della giornata: i Dot non si parlano.
Aveva ragione, ed era scritto nel codice: a ognuno si diceva il capo e i
sottoposti, e nei reparti non ce ne sono. Un'azienda in cui ognuno conosce
solo il direttore non e' un'azienda, e' una fila allo sportello (D416).

E sul guardiano Gio ha deciso al contrario di come avevo proposto io: non si
allenta, si copre. Avevo in mente la regola giusta per i numeri dopo
«token»; lui ha visto che la regola giusta non esiste, perche' un PIN e' un
numero anche lui, e che il punto era un altro: le consegne vanno guardate
tutte, e quello che non si sa se e' un segreto lo decide una persona, una
volta (D417).

## 14 ottobre 2026 — La cartella dal vivo

Le sessioni azzerate, Gio ha chiesto di finire la cartella dal vivo prima di
rimettere in moto i Dot. La scelta che conta e' stata non usare un
osservatore del disco: rileggere ogni 2,5 secondi quello che e' aperto
nell'albero e' lo stesso ritmo con cui la finestra guarda gia' le schede, e i
conti stanno in un modulo che node prova da solo, senza accendere il guscio.
La rilettura del codice prima del commit ha trovato due cose: una cartella
chiusa in cui era nato un file non portava nessun segno, perche' si
guardava solo dentro le cartelle lette; e l'albero chiedeva i Dot a
`dot.js` prima che fosse avviato (D418).

## 14 ottobre 2026 — Chiedere invece di supporre

Ripartito S0ex1, nel pomeriggio la fase 1 si e' fermata di nuovo, e il
motivo era lo stesso di tre problemi diversi: nessuno chiedeva. Il Dot che
doveva avere il parere del legale non poteva chiederlo, e se l'e' scritto
da solo. Il capo ha bocciato una «password» che era il nome utente di Gio,
e io l'ho ripetuto a Gio come un fatto. E i Dot su Antigravity non potevano
scrivere nella chat del progetto che avevamo fatto il giorno prima, perche'
la chat passava da uno strumento di NOVA, e fra le CLI ce l'ha solo Claude.
Gio l'ha detto in una riga: la comunicazione serve a non rifare le cose
cento volte.

La scelta che conta e' stata non aggiungere uno strumento ma una riga di
testo, `CHIEDO A`: la scrive qualunque cervello, e NOVA la legge dopo il
turno. Lo stesso per il capo, che una domanda la fa con `DOMANDA:` al posto
del voto (D419).

La sera, un'ora dopo il riavvio, la cosa funzionava: quattro domande al
legale, otto messaggi nella chat, e 1.25, fermo dalla mattina, chiuso col
parere avuto. Ma Gio vedeva pochi scambi fra colleghi, e aveva ragione per
un motivo che non era il D419: la chat si leggeva solo al compito dopo, e
un compito puo' durare mezz'ora. E una domanda al legale era arrivata
tagliata, per colpa mia (D420).

## 15 ottobre 2026 — Parlarsi davvero, in piu' alla volta

La mattina Gio ha chiesto perche' i Dot andassero cosi' piano, e ha visto
che le loro chat stavano tutte nel gruppo, senza nessuno che parlasse con
nessuno. Le due cose avevano la stessa radice: l'azienda era fatta di Dot
che lavoravano da soli e in fila. Il 14 ottobre nove compiti erano andati
uno dopo l'altro; la sera sei compiti di misura si erano chiusi a vuoto in
cinque minuti, perche' la scheda video era occupata da un gioco; e la fase
1 era arrivata a 1.38 anche perche' il metodo faceva ripetere ogni
risultato, rapporti compresi.

Con Gio abbiamo deciso tre cose, e le ho fatte insieme: il collega risponde
lui, e chi chiede aspetta (D421); un reparto occupato ha degli aiuti, e si
ripete solo quello che si misura o si conta (D422); un compito che ha
bisogno della scheda video aspetta che si liberi (D423). Per la scheda ho
scartato i contatori della GPU: a PC fermo una WebView ne usava il 18%, e
una soglia avrebbe sbagliato nei due versi. Il nome del programma, che il
Dot vede, e' piu' sicuro.

Scrivendo la prova sono venute fuori tre cose. Una risposta scritta prima
della consegna si mangiava la consegna, perche' una risposta continua fino
alla riga per NOVA dopo: le risposte vanno in fondo, e la regola lo dice.
Nella conversazione dell'harness la risposta compariva prima della domanda
quando arrivava nello stesso secondo, e adesso viene sempre dopo. E nella
prova dell'APM, nel progetto con due compiti per lo stesso Dot, AR e' stato
chiesto piu' di una volta: quando non trova un aiuto, il compito dopo per lo
stesso reparto glielo richiede. Non e' un errore, ma costa una domanda al
cervello grande ogni volta, ed e' fra le idee.

## 15 ottobre 2026, sera — Una misura alla volta

Il metodo nuovo ha funzionato per tre ore: alle 14:57 sono partiti cinque
compiti insieme, AR ha trovato tre aiuti, e alle 16:38 la fase 1 aveva
chiuso nove compiti. Ma quando Gio ha chiesto come andava, il progetto
era fermo da piu' di tre ore. *dati-aiuto-1* aspettava la scheda video per
1.36, e aveva scritto «python.exe»: le misure che la occupavano erano
script Python, ma finite quelle restavano accesi i quattro Python
dell'estensione di Claude, e NOVA li avrebbe aspettati fino alle 21:51.

Guardando perche' la scheda fosse occupata, e' venuto fuori un difetto piu'
grosso, mio: gli aiuti del D422 avevano fatto partire insieme due misure
sulla stessa scheda, 1.33 e 1.34, e poi 1.35 mentre 1.33 andava ancora. Lo
aveva scritto lo stesso *dati-aiuto-1* nella chat del progetto, con i PID.
Con Gio abbiamo fermato il progetto e corretto: i compiti sulla scheda li
segna l'Architetto e vanno uno alla volta (D424), e chi aspetta la scheda
da' il PID di chi la occupa (D425). Per sapere chi usa la scheda ho provato
`nvidia-smi`: su Windows elenca ogni programma con una finestra, e non
serve.

Una cosa resta da guardare: la consegna di 1.35 comincia con «Sto
eseguendo la ripetizione indipendente», cioe' e' un pezzo di lavoro, non
una consegna. La rifara' il piano nuovo, ma il perche' va capito.

## 16 ottobre 2026 — Il giudice che teneva la scheda

Gio mi ha chiesto di fare da supervisore: guardare cosa fanno i Dot,
registrare i problemi, capire come risolverli, e fare anche l'utente per
vedere se la chat serve davvero. La prima supervisione ha trovato il
progetto fermo dall'01:06. Dopo il D424 le misure andavano una alla volta,
ma non partivano lo stesso: la scheda era occupata da un `llama-server` di
NOVA con piu' di 10 GB. Ho pensato al modello di casa, e l'ho chiesto a Gio
come se lo fosse; guardando la configurazione era CLM, il giudice, che il
demone accendeva all'avvio. Gio ha risposto con un principio: quello che
non si usa non deve stare acceso. CLM si usa, ma di rado: adesso si accende
alla prima domanda e si spegne quando nessuno lo chiede, o quando la scheda
serve a una misura (D426).

La seconda cosa era piu' grave, perche' era la stessa del 14 ottobre:
nessuno chiedeva a chi doveva decidere. I Dot hanno capito che serviva una
decisione di Gio, l'Architetto ha fatto perfino un compito per
«portargliela», e quel compito ha scritto una scheda in una cartella e un
messaggio nella chat del progetto. A Gio non e' arrivato niente. Adesso un
Dot chiede all'utente come chiede a un collega, e la domanda arriva da Nova
(D427).

Resta da capire perche' compiti come «In attesa della scheda video» si
chiudano come fatti, col capo che scrive «non vale come fatto» e da' 8.

## 17 ottobre 2026 — Una notte a guardarli

I Dot hanno lavorato tutta la notte, e io ho guardato ogni ora. La fase 1 di
S0ex1 si e' chiusa alle 04:09, con tutte le misure ripetute e uguali:
Qwen2.5-1.5B 10 risposte giuste su 18, Phi-3.5-vision 12 su 18, e i file da
15.870 a 19.559 token che non stanno nei 12 GB. Le attese per la scheda
video col PID hanno funzionato con ogni partita di League, e il client
aperto non ha piu' bloccato niente dopo la soglia dei 4 GB decisa da Gio.

Il risultato che conta e' di 2.3: le forme che un modello legge sono il
testo e il dizionario, che non risparmiano token; le forme che li
risparmiano, i modelli non le leggono. Per la fase 3 Gio ha approvato il
testo, le tabelle senza perdita (F5-tab) e il dizionario, e vuole che le
forme non testuali si misurino prima di scartarle. Alle 07:26 e' arrivata la
prima domanda vera di un Dot all'utente (D427): il primo tentativo scriveva
«CHIEDO A gio di ...:», e il nome e' stato preso fino ai due punti; quattro
minuti dopo il Dot ha richiesto bene. Gio ha risposto alle 10:40, e il
compito e' ripartito da dove aspettava.

Leggendo le chat Gio ha visto una cosa che io leggevo dal diario e non
dall'harness: i Dot scrivono in markdown, e nell'harness una tabella era una
fila di `| :--- |`. Adesso le chat dei Dot usano lo stesso lettore delle
risposte di NOVA (D428). Dalla notte restano tre idee: la memoria video dei
Dot come impostazione di NOVA, «CHIEDO A» col nome dell'utente, e il
cervello che fa le revisioni.

## 17 ottobre 2026, pomeriggio — Rispondere due volte

Facendo l'utente per Gio ho visto la cosa che una prova non aveva visto:
la sua risposta si e' persa due volte nello stesso compito. Prima ricerca,
al passo dopo, gli ha rifatto la stessa domanda, parola per parola: la
risposta era nella conversazione, e la conversazione di una CLI e' corta.
Poi Gio ha risposto dalla scheda di ricerca, con il bottone che la scheda
gli metteva davanti, e la risposta e' diventata un compito in coda dietro a
quello che la aspettava. L'ho passata io come messaggio, con le sue parole.

Sono due difetti diversi con la stessa radice: che il Dot aspettava Gio lo
sapeva solo il turno che aveva chiesto. Adesso lo sanno la scheda, che
lo dice e mette il messaggio davanti, l'affida, che diventa la risposta, e
il compito, che tiene le risposte e le porta a ogni passo (D429).

## 17 ottobre 2026, sera — Il limite che non era un limite

Riavviata NOVA col D429, ho trovato S0ex1 fermo dalle 16:50. Alle 15:55
Claude Code aveva detto ai Dot «You've hit your session limit · resets
5:10pm»; NOVA sa aspettare una quota finita dal 13 ottobre (D414), ma la
riconosce da una lista di parole, e «session limit» non c'era. Cosi' tre
compiti sono falliti, la fase non e' andata e il progetto si e' fermato
venti minuti prima che il limite tornasse. Peggio, nei ricercatori il
revisore senza quota diventava una revisione «illeggibile», e il passo del
cervello piccolo restava senza che nessuno l'avesse guardato.

Claude Code non dice fra quanto torna ma a che ora: adesso NOVA legge l'ora
e aspetta fino a li' (D430). E io non me ne sono accorto per tre ore e
mezza, perche' il controllo dopo quello delle 14:02 non era partito: e'
scritto in `dove_ho_sbagliato.md`.

## 17 ottobre 2026, notte — «Sono gia' fatti»

Due volte nello stesso pomeriggio l'Architetto ha scritto, nella consegna
della fase 2, che 2.1, 2.2, 2.3 e 2.4 erano gia' fatti e non si
rilanciavano, e due volte l'APM li ha riaffidati: lui leggeva l'elenco dei
compiti, e una fase non andata, per una regola del D403, si rifa' tutta.
Due Dot hanno capito e si sono rifiutati; gli altri hanno rifatto il lavoro,
e la consegna di 2.1 e' stata sovrascritta. Se n'e' accorto il revisore di
ricerca, prima di me.

Quello che l'Architetto sapeva lo diceva in prosa, dove nessun programma lo
legge. Adesso ha un segno, «(fatto)», come «(scheda video)», e il suo
prompt dice cosa vuol dire (D431).

## 23 ottobre 2026 — La ripartenza e la domanda citata

Alla ripartenza di S0ex1, dopo cinque giorni di pausa, l'APM non vedeva il
progetto: l'indice dei progetti, il registro delle decisioni e altri file
erano nella copia di `%APPDATA%` che Windows tiene per l'app di Claude, da
cui avevo aperto NOVA. L'errore e' mio, ed e' scritto in
`dove_ho_sbagliato.md`. Con Gio li ho rimessi al loro posto, e alle 13:08
NOVA e' ripartita col D431: il piano 31 ha rilanciato solo 2.19 e 2.20, le
due ripetizioni di LLMZip fermate il 18 dalle partite e dallo spegnimento
del PC, e tutte e due hanno consegnato senza disturbo.

Poi ricerca, rifacendo la proposta delle famiglie, ha chiesto a Gio di
approvarle, e Gio ha approvato: si esplora, non si scartano idee che possono
funzionare. Nel rapporto, per documentare la domanda, ricerca l'ha citata
con la sua riga `CHIEDO A utente:` fra apici, e NOVA l'ha letta come una
domanda nuova, col rapporto attaccato sotto. Il Dot ha aspettato Gio di
nuovo; gli ho ridato io la sua risposta, come lui ha voluto. Adesso una riga
citata e' testo, e una domanda che comincia con una gia' risposta e' la
stessa (D432).

## 24 ottobre 2026 — Le decisioni di Gio, e il tetto dei turni

Gio ha deciso sui dubbi del legale: provenienza dei testi, fonti solo per
uso interno, i suoi dati fuori da ogni cosa pubblica, log pseudonimizzati;
l'inventario delle licenze di codice e modelli da fare; la domanda sui
diritti, gia' chiusa il 12 ottobre, da non rifare; il brevetto da valutare
secondo quanto conta la scoperta. Le sue parole sono andate al progetto come
cambio, e il piano 32 ha messo l'inventario nella fase 3.

L'inventario pero' si e' fermato dopo 26 minuti sul tetto dei turni di
Claude Code. Non era un guasto, e la sessione era aperta: per un Dot era
comunque un compito non andato, da rifare dopo la revisione della fase.
Adesso riprende una volta, nella stessa sessione, come un compito andato
oltre il tempo (D433).

## 24 ottobre 2026 — L'ora legale di domani

Provando il D433 sul PC Windows, la prova delle automazioni e' caduta per
la prima volta: stanotte torna l'ora solare, e per «ogni mattina» di domani
il demone diceva le 7 e il Python le 8. Il demone toglieva sempre il fuso di
adesso, e su Windows non sapeva nemmeno chiedere quello di un altro giorno.
Adesso lo chiede, e lo chiede per il giorno giusto (D434).

## 25 e 26 ottobre 2026 — Lo stress test

Gio e' stato via buona parte del giorno e mi ha chiesto di rispondere ai Dot
al suo posto, con ambizione: per lui S0ex1 e' uno stress test, per capire se
i Dot lavorano bene e concludono qualcosa. I Dot sono stati onesti: 3.17 e
3.18 hanno detto che la forma di oggi, sui documenti veri, costa token
invece di risparmiarli. Ho chiesto un cambio, e il piano 33 ha messo prima
del prototipo la ricerca di forme nuove sul corpus vero. Il controllo
indipendente ha trovato incompleto l'inventario delle licenze due volte,
finche' la v3 e' risultata esatta. E un aiuto di amministrazione ha
chiesto al legale come registrare le mie risposte, perche' non diventassero
contributi di Gio.

Guardando i diari ho visto dove si perde tempo: il ricercatore rifaceva coi
cervelli grandi passi che il revisore bocciava ogni volta, e dopo un passo
scaduto rifaceva il piano e i passi gia' fatti. Adesso, dopo due salite, i
passi dopo partono piu' su (D435), e una riprova riparte dal passo dove era
(D436).

## 4 novembre 2026 — I controlli che vanno oltre il tempo

Il PC di sviluppo si spegneva per la ciabatta, non per il carico: Gio l'ha
cambiata, e si riprende dai punti aperti dello stress test. Il primo e' del
26 ottobre: la revisione della fase 3 non ha risposto in quindici minuti, e
il progetto si e' fermato, mentre un compito dei Dot nello stesso caso si
riprova. Adesso si riprova anche un controllo dell'APM, una volta e col
tempo di un compito (D437).

Poi Gio ha deciso gli altri punti. Il legale dopo una fase non ferma piu'
il progetto: i suoi dubbi vanno all'Architetto, detti suoi e non di Gio, e
diventano compiti (D438). Una domanda a Gio aspetta un'ora, poi il Dot va
avanti con l'ipotesi piu' ambiziosa, e se Gio risponde dopo la risposta va
al progetto come cambio (D439). E un progetto puo' essere un esperimento,
col legale solo prima del rilascio (D440): S0ex1 lo diventa.

## 5 novembre 2026 — Il motore guasto

S0ex1 e' ripartito come esperimento, e la sera del 4 i compiti sul gradino
«rapido» fallivano in 4 secondi: Antigravity, aggiornato il 30 ottobre, si
chiudeva da solo. L'ho fermato. Con Gio abbiamo rimesso la versione del 24,
il progetto e' ripartito, e poco dopo Antigravity si e' aggiornato da solo
a una versione che funziona; ma 4.2 e' andato oltre la mezz'ora due volte
ed e' fallito, sempre su «rapido». Adesso un compito il cui motore non
risponde si rifa' una volta dal gradino sopra (D441).

Nel pomeriggio 4.4 ha consegnato con «rapido», il capo gli ha dato 5, e
Claude, a rifarlo, e' andato oltre la mezz'ora: il compito e' risultato
fallito, e la consegna di «rapido» persa. Adesso il rifacimento si riprova
una volta, e se non va resta la consegna di prima (D442).

In serata la fase 4 non e' andata: 4.2, 4.4 e 4.7 sono falliti, i primi due
prima delle correzioni di oggi, il terzo per due passi oltre la mezz'ora
anche con Claude. Il piano 38 dell'Architetto diceva «Fatto (riga ...)» in
testa ai compiti gia' fatti, invece del segno in fondo, e l'APM li ha
riaffidati; i Dot se ne sono accorti da soli. Adesso anche «Fatto» in testa
vale (D443).

## 6 novembre 2026 — Il giorno in cui i Dot hanno lavorato da soli

I miei controlli sono arrivati con un giorno di ritardo, e S0ex1 e' andato
avanti senza di me: dopo uno spegnimento del PC e' ripartito da solo, e la
fase 4 ha chiuso quasi tutti i compiti. Gio se n'e' accorto dal piano di
Claude quasi esaurito: si aspettava che Nova gli chiedesse se riprendere.
Adesso glielo chiede (D444). Sulla scelta di 4.13, che toccava a lui, mi ha
detto di rispondere io: ho approvato C v3 solo come riferimento, e ho
chiesto G3 sui log per intero e una forma ibrida fra G4 e le correzioni.
Finito questo giro, Gio vuole fermare S0ex1 per qualche giorno.

## 14 novembre 2026 — Il piano al forte, il codice al debole

Il 7 Gio ha fermato i Dot. Il 12 mi ha chiesto se sono finalmente veloci ed
efficienti, e ho contato novembre: 31 ore di lavoro dei cervelli, quasi un
terzo in turni rotti, 19 ore su Claude, e 15 voti su 38 sotto il 6. Piu'
robusti si', veloci no. Gio ha proposto lo schema che ha visto funzionare
altrove: il piano a un modello forte, il codice a uno piu' debole. Gli ho
detto che NOVA lo fa gia' a meta', e che manca quello che lo fa rendere:
compiti piccoli, e una prova che passa o non passa. Come esecutore ha
tenuto Antigravity, e ha voluto che la prova la lanci solo il Dot, senza
che NOVA esegua niente. Adesso un compito di codice ha la sua prova nel
piano, e non e' fatto se non passa (D445). Si prova sul compito 5.1 di
S0ex1.

## 19 novembre 2026 — Le parole che nessuno ha detto

Gio provava la voce dal vivo, e nella trascrizione sono comparsi «¿Qué» e
«saber» mentre non parlava: NOVA si e' interrotta due volte per scusarsi. Mi
ha chiesto una cancellazione del rumore, come Krisp su Discord. Era gia'
successo il 9 ottobre, e l'idea era scritta, con RNNoise come strada: non
l'avevo mai fatta. Guardando il codice ho trovato che il guadagno automatico
che avevo messo io gonfiava il rumore fino a venti volte, e che il commento
diceva il contrario. Adesso il microfono passa da RNNoise, un cancello manda
silenzio quando nessuno parla, e il guadagno lavora solo sulla voce (D446).
L'ho misurato con una voce vera e dei rumori fatti da me; con la voce e il
microfono di Gio lo dira' la sua prova.

## 26 novembre 2026 — Brilla, Nova

Gio dice che col nome solo NOVA si attiva sempre, e che a un «basta» detto
per i fatti suoi risponde «non ho fatto niente». Le due cose erano scritte
nel codice come scelte: «No, va» vale come «Nova» perche' whisper lo
trascrive cosi', e le parole per fermarla si ascoltavano anche da
dormiente. Adesso al posto del nome si puo' mettere una frase, come la
«Brilla Nova» che ha proposto Gio: servono tutte e due le parole. E un «basta» a NOVA
dormiente e ferma non ha piu' risposta (D447).

Sul PC Windows la suite si e' fermata a meta': Defender, con le firme di
oggi, ha preso il demone di prova appena costruito per un programma
sospetto e l'ha tolto. Gio ha escluso la cartella dei binari di prova, e al
secondo giro e' caduta una prova mia del D445, che perdeva una riga quando
quattro processi scrivevano nello stesso file: corretta anche quella.

## 27 novembre 2026 — Il portale

Gio ha rispolverato un tablet vecchio, un Galaxy Tab A8, e vuole che
diventi «solo NOVA»: una specie di Alexa, dove sul tablet ci sono lo
schermo, il microfono e l'altoparlante, e il lavoro lo fa il PC. Lui ci
metterebbe sotto Linux, o un kernel giusto per i driver, e sopra tutto in
Rust. Sul tablet si puo' fare quello che si vuole.

Il primo pezzo e' dalla parte del PC, e serve qualunque cosa ci sia poi sul
tablet: NOVA non aveva nessuna porta di rete, parlava solo con la sua
finestra, su una pipe. Adesso ha il portale (D448): spento di serie, cifrato,
e ci si entra solo con un codice che vale una volta, quello che il pannello
mostra come QR. La parte piu' comoda e' stata scoprire che il demone serve
un collegamento qualunque, purche' porti righe: dopo il saluto il tablet e'
servito dalla stessa funzione che serve la finestra del PC.

Il PC non vedeva il tablet per due motivi in fila: il primo cavo portava
solo corrente, e col secondo il driver Samsung del 2022 non partiva (codice
10). Tolto quello, Windows ha usato il suo, e il tablet ha risposto.

Per il tablet esiste una versione di Ubuntu Touch, con kernel e driver di
Samsung sotto e Linux sopra: e' la strada piu' vicina all'idea di Gio. E'
costruita sui driver di Android 11 e il tablet e' su Android 14: se si
installa da li' e' ancora da verificare.

La sera stessa NOVA e' comparsa sul tablet (D449). Prima una prova a
vuoto, per sapere se dal mio ambiente si costruisce un'app Android in Rust:
si', con Tauri 2, lo stesso della finestra del PC, e sul Tab A8 una pagina
ha chiesto una cosa a Rust e ha avuto risposta. Poi il programma vero, che
e' quasi solo colla: le pagine sono quelle del guscio, il canale e' quello
del portale, e quello che uno schermo mostra per un evento e' uscito dal
guscio per stare dove lo leggono tutti e due. L'orb sul tablet e' lo stesso
shader di quello sul desktop, e gira.

Due inciampi di macchina, non di codice: il tablet dopo un riavvio resta
bloccato finche' qualcuno non mette il PIN, e fino ad allora un'app appena
installata non esiste; e Gradle, attraverso il proxy del mio ambiente,
ogni tanto si prende un «troppe richieste» da Maven e va rilanciato.

## 28 novembre 2026 — Il tablet sul NOVA vero

Poco dopo mezzanotte Gio ha acceso il portale, e il tablet si e' abbinato
al suo NOVA dalla rete di casa: nella scheda Portale e' comparso «SM-X200»,
collegato. Fino a li' l'avevo provato solo con un NOVA di prova, dal cavo.

Il tablet intanto era stato girato in orizzontale, e li' la pagina aveva
due difetti che in verticale non si vedevano: dopo la tastiera restava
spostata, con l'orb fuori dallo schermo, e riaperta a filo gia' teso diceva
«cerco il PC» mentre era collegata. Corretti (D450).

Nel pomeriggio Gio dice che sul tablet l'orb va a due fotogrammi al
secondo, e che Android e' troppo pesante. L'ho misurato dal cavo: 5,5, e il
colpevole e' l'orb, non Android. Fa un conto pesante per ogni pixel, e sul
tablet l'avevo messo grande mezzo schermo; a un quarto dei pixel va quattro
volte piu' svelto. Adesso si regola da solo (D451): 39 al secondo, e a
guardarlo e' solo un po' piu' morbido. Un sistema piu' leggero sotto non
l'avrebbe cambiato: la scheda video resta quella. La pulizia del tablet
serve per la batteria e la memoria, e resta da fare.

Poi il tablet e' stato ripristinato, e Gio ha chiesto la cosa che voleva
dall'inizio: che si accenda su NOVA, non su Android. Sotto Android resta, ma
non si vede: NOVA e' la schermata di casa, a tutto schermo, senza blocco, e
centotredici programmi di Google e di Samsung sono spenti (D452). Dopo il
riavvio c'era NOVA, gia' ricollegata al PC.

Due cose le ha viste lui guardandolo. Che un tablet a cui si parla non ha
bisogno di una chat sempre aperta: basta l'orb, e il resto al tocco. E che
a riposo l'orb era troppo acceso: avevo messo io «quiete» a ogni
collegamento, che e' l'orb sveglio, senza chiedere al PC se la voce
dormisse.

Il ripristino ha mostrato anche un difetto del portale: il tablet era
sparito da un'ora e il PC lo dava ancora collegato.

Piu' tardi Gio guarda l'orb sul tablet e dice quello che i numeri non
dicevano: e' fluido, ma «la qualita' e' pessima», sembra in 120p, e lo
schermo e' buono. Per tenere i fotogrammi avevo tolto pixel: 238 di lato,
stirati su 672. Propone dei filmati gia' pronti; ne scrivo il registratore,
e intanto lui ci ripensa: meno particelle e basta, senza complicarsi la
vita. Ha ragione lui due volte: sull'orb, che e' suo, e sulla strada piu'
corta.

Ho provato le combinazioni sul tablet e gliele ho mandate affiancate. Con
14 passi nella nuvola invece di 56, e 2 strati di rumore invece di 4, nello
stesso tempo ci stanno piu' del doppio dei pixel per lato, e l'orb si
riconosce (D453). Sul PC resta quello di prima, lettera per lettera. E
adesso riempie lo schermo: il 90% del lato corto.

Misurando ho trovato un difetto del giorno stesso. La regola che fa
scendere i pixel scartava i fotogrammi piu' lunghi di mezzo secondo,
prendendoli per pause; con l'orb grande e il disegno pieno duravano 590 ms
tutti, e l'orb restava fermo a 1,7 al secondo. Col disegno leggero il
tablet non ci arrivava: l'ho trovato solo perche' volevo un numero preciso
da scrivere in un commento.

Gio lo guarda e dice che va a pochi fotogrammi, e di togliere un quarto
delle particelle. Prima di toglierle ho contato i disegni veri sul tablet:
a riposo erano 7 al secondo, e li avevo voluti io, poche ore prima, per
risparmiare corrente. Le particelle non c'entravano. Gliel'ho detto, e ha
scelto di togliere il freno: adesso a riposo l'orb gira a 33 al secondo
(D454). Costa corrente, e l'ho misurata: attaccato al PC il tablet si
scaricava a 236 mA, adesso a 492.

La sera Gio chiede se adesso il tablet si usa gia' a voce. No: mostra
l'orb, ci si scrive, ma il microfono e l'altoparlante sono ancora quelli
del PC. E' il pezzo che manca, e lo divido in tre: l'orecchio, la bocca, e
chi risponde quando il PC e il tablet sentono la stessa frase. Perche' Gio,
alla domanda su chi deve ascoltare, ha risposto: tutti e due.

L'orecchio (D455). Il tablet apre il microfono e lo manda al PC, che ci
cerca la frase di risveglio come fa sul suo. Gli avevo scritto che il
tablet avrebbe mandato solo quando c'e' suono; letto il ciclo della voce,
ho cambiato: manda sempre, cosi' la regola e' una sola, quella collaudata,
e gliel'ho detto. La cosa che non mi aspettavo e' che «tutti e due» chiede
subito un padrone della conversazione: le fasi della voce sono una sola per
tutto il programma, e con due orecchi nella stessa stanza NOVA si sarebbe
svegliata due volte.

Il microfono in Rust per Android si costruisce al primo colpo, con la
stessa libreria del PC. La frase detta davvero al tablet resta da provare
col tablet in mano: per ora la risposta esce dal PC.

Poi l'errore della giornata. Il cavo del tablet non andava, e la versione
col microfono l'avevo solo costruita. Tornato il cavo, l'ho installata:
non partiva. Sul tablet che e' solo NOVA vuol dire schermo vuoto, e Gio
l'aveva li' davanti. Ho rimesso quella di prima in meno di due minuti, e
gliel'ho detto subito. Mancava la libreria del C++, che il microfono su Android si
porta dietro; costruendo non si vede, si vede al primo avvio. Corretto, e
adesso c'e' un controllo che guarda dentro l'APK prima di installarlo
(D456): su quello sbagliato elenca i venticinque simboli che mancavano.

Gio prova da fuori casa e scrive: ascolta, ma l'audio non si sente. E'
giusto cosi', gliel'avevo detto, ma e' anche la prova che l'orecchio
funziona e che senza la bocca non serve: chi parla al tablet non sta
davanti al PC. Fatta la sera stessa (D457). La voce di NOVA va al tablet
sullo stesso filo, a pezzi, e il tablet la suona; quando la conversazione
e' del tablet esce da li', quando e' chiusa torna al PC. C'e' anche una
nota di prova, che serve a me: con nessuno in casa, la suono dal tablet e
guardo dal suo microfono se si e' sentita.

## 29 novembre 2026 — NOVA che si parla da sola

Poco dopo mezzanotte Gio e' a casa, davanti al tablet: la voce esce, la
sente. E NOVA si parla da sola. Dice una frase, la sente dal microfono del
tablet, crede che qualcuno le stia parlando sopra, si ferma e si risponde.
Sul PC non succede perche' Gio ha le cuffie, e nel pannello ha acceso
«interrompibile» apposta per poterle parlare sopra.

Gio fa due osservazioni giuste: Gemini sul telefono, a volume alto, non si
sente; e nemmeno Alexa. Loro tolgono dal microfono quello che esce
dall'altoparlante. E' quello che va fatto, sul tablet, col prossimo
passo. Stanotte la cosa piu' corta, sul PC (D458): mentre NOVA parla dal
tablet il microfono del tablet non conta, e nemmeno per mezzo secondo
dopo. Il mezzo secondo l'ho misurato, dopo che Gio ha alzato il volume
apposta: una nota ci mette 0,37 secondi a tornare.

Nel pomeriggio Gio la usa davvero, dal tablet: cerca un box in affitto.
NOVA gli risponde con i prezzi della zona, gli chiede la via, lui
risponde, e poi silenzio; nella chat, «conversazione chiusa». Dice che e'
rimasta bloccata. Dal registro non era bloccata: stava cercando, per la
settima volta in otto minuti, e la ricerca e' finita un minuto e mezzo
dopo che il modello vocale aveva chiuso la conversazione. Quella risposta
non l'ha sentita nessuno.

Perche' abbia chiuso non lo so, e questo e' il primo difetto: il registro
aveva l'inizio e la fine. Adesso la conversazione lascia il suo conto,
senza le parole (D459). Il secondo: chiudere con un lavoro in corso
buttava via la risposta; adesso la chiusura aspetta. Il terzo: due minuti
di attesa muta, da un tablet, sono un blocco anche quando non lo sono;
adesso ogni tanto si sentono due note piano.

## 30 novembre 2026 — Il tablet impara la stanza

Gio ha detto si' alla cosa che aveva indicato lui: togliere dal microfono
del tablet la voce che esce dal suo altoparlante, come fa Gemini sul
telefono. Android lo sa fare, se l'audio si apre come in una chiamata.
Cambiato il programma del tablet, installato, suonata la nota di prova: dal
microfono non torna quasi niente. Sembrava fatta.

Non lo era, per tre ragioni, e le ho trovate tutte prima del commit ma
due le ho trovate sul tablet di Gio. La prima: ho chiuso e riaperto NOVA
sul PC, il tablet si e' ricollegato, e per il PC non ascoltava piu'. In
quel modo Android, quando il microfono riparte, cambia strada al suono e
chiude il flusso; il programma non se ne accorgeva. Qualche minuto di
tablet sordo, poi la versione di prima, poi la correzione: il flusso che
cade si riapre.

La seconda e' la piu' istruttiva. Una nota ferma non e' una voce: la
toglie anche chi toglie i rumori. Ho fatto un parlato finto, vocali in
fila che cambiano quattro volte al secondo, e l'ho suonato dal tablet. Nei
primi dieci secondi ne torna da un terzo a un quinto; poi, di colpo, niente. Il tablet
impara la stanza, e gli serve tempo: una dozzina di secondi di voce, ogni
volta che riapre il microfono. Se avessi riacceso l'interruzione sulla
fiducia, NOVA si sarebbe risposta da sola alla prima frase dopo ogni
avvio. Adesso il PC guarda: finche' la voce di NOVA torna dal microfono,
a NOVA non si parla sopra; quando per due secondi non torna piu', si'.

La terza e' mia e basta. Per una di queste prove ho chiuso NOVA col
controllo e la chiusura nello stesso comando, e NOVA era sveglia: chiamata
dal tablet meno di mezzo minuto prima. L'ho scritto subito a Gio.

Per misurare ho installato sul PC, due volte, una NOVA non ancora
committata: senza il demone nuovo il parlato di prova non c'era. E'
l'ordine rovescio del solito, e l'ho fatto sapendolo: la stessa copia e'
poi passata dalle suite prima del commit.

Resta la prova vera, che non posso fare io: Gio che le parla sopra.

## 1 dicembre 2026 — «Un piccolo errore tecnico»

Gio prova il tablet la sera, e mi incolla la conversazione. Chiede la
posta; NOVA dice che controlla, poi che non riesce. Chiede perche'; NOVA
dice che sta ripristinando «i collegamenti interni». Lui, da programmatore,
suggerisce l'accelerazione hardware di Chrome; NOVA dice che la sta
verificando. Alla fine Gio conclude che ha fatto un casino lui, e chiude.

Non l'aveva fatto lui, e NOVA non stava verificando niente. Antigravity
quel giorno ha tolto i modelli Flash; NOVA l'elenco dei modelli lo legge
una volta al giorno, e per il resto della giornata ha chiesto un modello
che non c'era piu'. Ogni richiesta falliva in due secondi. La voce
riceveva l'errore e, invece di dirlo, raccontava una riparazione.

Il registro non mi ha aiutato: nove righe con scritto «errore», e nessuna
con scritto quale. L'avevo fatto io due giorni prima, per sapere perche'
una conversazione si chiude, e mi ero fermato al si' o no. Per saperlo ho
fatto a NOVA una domanda di prova, e l'errore e' arrivato per intero.

Leggendo ho trovato anche un guaio mio di ieri. Il tablet che toglie
l'eco toglie anche i rumori, e una stanza zitta gli arriva come zero. Il
PC, uno zero, lo prende per un microfono spento, e aspetta cinque secondi.
Quello zero l'avevo visto nelle misure e mi era piaciuto.

La parte buona: Gio le ha parlato sopra una volta, e si e' fermata. Da
sola non si e' interrotta mai. L'eco che resta con una voce vera pero' e'
venti volte quella del mio parlato finto, e tocca la soglia.

## 11 dicembre 2026 — Dove vanno sette secondi

Gio ferma il tablet e dice di riprendere da dove eravamo: ottimizzazioni,
migliorie. Gli propongo quattro cose, lui dice tutte, in ordine, e ne
aggiunge undici: nomi di programmi e di skill da segnare come strumenti
possibili. Li ho letti uno per uno e scritti in `idea/`. Quasi tutti si
offrono come server MCP, e NOVA quella porta l'ha costruita e non l'ha
ancora aperta: prima serve la difesa da quello che ci entra.

La prima delle quattro e' la velocita'. Una domanda da niente, sette
secondi. Prima di toccare il codice ho lanciato Antigravity da sola, come
la lancia NOVA: sette secondi. Con tre modelli diversi: sei, sei, sei. Il
tempo non era nostro e non era del modello: era di un programma che a ogni
domanda nasce, si presenta a Google, si prepara, risponde e muore.

Nel suo aiuto c'e' un modo per non farlo morire: una riga per domanda,
dentro lo stesso programma. Come si scrive quella riga non c'e' scritto, e
l'ho trovata chiedendoglielo: a ogni tentativo sbagliato rispondeva con un
errore un po' piu' preciso. Tenuta accesa, la seconda domanda costa quattro
secondi e mezzo invece di sette, e non devo piu' rimandarle la
conversazione ogni volta.

Costa 200 MB finche' e' accesa, quindi si spegne dopo dieci minuti che
nessuno parla. E se qualcuno ferma NOVA a meta' di una risposta, lei cade
con la risposta: un programma che agisce sul computer senza nessuno che lo
aspetta e' la cosa da non lasciare mai in giro.

Misurando ho trovato anche che l'accesso di Claude Code era scaduto, e che
NOVA non lo sapeva. Detto a Gio: lo deve rifare lui.

Lo stesso giorno, la sera, le prove che cadono ogni tanto. Ne avevo
segnate quattro in due mesi, ognuna con la stessa frase: «da sola passa».
Le ho prese una per una, e questa volta senza toccare niente prima di
sapere perche'.

La prima l'ho rifatta a mano tre volte di fila sul PC, a macchina ferma,
e alla terza e' caduta: la ricerca dei modelli sul disco ha venti secondi,
e ogni volta arriva un po' piu' in la'. La terza lettura trova un modello
che le prime due non avevano trovato, completa la configurazione, la
salva. E il salvataggio butta via quello che non conosce. Non era una
prova instabile: era un difetto che si vedeva solo quando il disco era
freddo al punto giusto.

La seconda era una riga: «se ci sono risultati, basta cosi'». Letta la
pagina mentre si carica, di risultati ce n'e' uno. La prova lo diceva da
ottobre, e io ogni volta avevo abbassato la soglia: prima tre, poi due.

Le altre due non le ho capite fino in fondo, e lo scrivo. A una ho tolto
una gara che c'era; dell'altra ho fatto in modo che la prossima volta dica
cosa ha visto.

Gio intanto ha messo un paletto sugli strumenti dell'elenco: se ne prende
l'idea, non il codice, e niente MCP. E quello d'attacco serve a provare
NOVA mentre la si costruisce. E' diventata una regola scritta.

Poi, a mezzanotte meno sette, il PC si e' spento. Avevo appena lanciato la
suite Windows, la stessa che quel giorno era passata tre volte. Gio: «come
una interruzione di corrente», e «quasi sempre mentre ci lavori tu». Nel
registro di Windows ce n'erano diciassette in due mesi, e io non ne avevo
scritto una. Il D463 resta li', con la suite a meta': prima di rilanciarla
decide Gio come.

## 13 dicembre 2026 — Un nome da tenere

Gio ha trovato una cosa per la parte del codice dell'harness: VSRustium,
VS Code rifatto in Rust. Il PC e' spento, e mi ha chiesto di segnarlo. Poi
mi ha dato un secondo nome, RScode: e' lo stesso progetto, che nel
frattempo ha cambiato nome, e la pagina nuova dice cose che la vecchia non
diceva, una versione per Windows per prima. E' in `idea/`, con quello che
ho potuto leggere e quello che non so: cosa intende prenderne, lo dira'
lui.

## 21 dicembre 2026 — Una cassa in mezzo alla stanza

Gio ha attaccato al PC una cassa col vivavoce: «provala un po'». Vuole che
sia l'hotspot di NOVA, parlarle da dove si trova.

La prima cosa che ho trovato non era nella cassa. Lui aveva scelto il suo
microfono dal pannello, il pannello diceva di si', e NOVA ascoltava ancora
dalle cuffie, col braccetto alzato. Otto ore di silenzio nel registro. Ho
spento e riacceso l'ascolto, e la cassa ha cominciato a sentire.

Poi le prove che potevo fare da solo: farla parlare e ascoltare quanto di
se' le torna nel microfono. Poco, quasi niente di comprensibile: il
vivavoce fa il suo mestiere. Ma io non sento, e le cuffie che potevano
farmi da orecchio erano mute. Per sapere se si capiva ho dovuto chiederlo
a Gio, con la voce di NOVA: «conta fino a tre e poi di': Nova, che ore
sono».

L'ha detto. NOVA si e' svegliata e gli ha risposto le 19:29. Erano le
20:29.

Dopo ha parlato con lei per un quarto d'ora, di treni per Bari e di una
SIM per l'antifurto dell'auto, e mi ha incollato tutto. Si legge una cosa
che funziona, e in mezzo «No, ma non mentire»: lei gli aveva detto di non
poter navigare, e un minuto dopo ha aperto Chrome. Ogni risposta vera gli
e' costata tre quarti di minuto.

L'ora, il microfono e quel «non posso» li ho corretti stasera. Il resto
sono numeri nel piano: e' lenta, sente male, risponde anche a chi non
parla con lei.

## 22 dicembre 2026 — «Hai fatto qualcosa di stranissimo»

Gio si sentiva solo la propria voce nelle cuffie, e ha pensato che fossi
stato io. Aveva ragione a pensarlo: il giorno prima avevo frugato nell'audio
di Windows, anche se solo per leggere. Ho guardato l'uscita, poi i
programmi, poi il microfono, e ho dato tre spiegazioni; quella buona l'ha
trovata lui, staccando tutto dalla corrente. Le cuffie si erano bloccate.

Staccandole pero' ha spento NOVA, e non lo sapeva nessuno dei due. Dieci
secondi senza microfono, cinque tentativi, e lei ha smesso di ascoltare per
sempre. L'ho visto nel registro mentre cercavo un'altra cosa.

## 29 dicembre 2026 — Il cloud vuoto

Gio ha detto di partire coi due difetti, e la cartella di lavoro non c'era
piu'. Mezz'ora a ricostruire: le patch c'erano, le impronte tornavano. Poi i
difetti: un microfono che manca adesso si aspetta, e NOVA ha un'uscita sua,
cosi' la cassa la usa solo lei.

Nel registro di Windows ho trovato uno spegnimento del 27, di notte, e ne ho
tratto che le mie compilazioni non c'entravano. L'aveva spento Gio, dal
pulsante.

Gio vuole vederla fare cose fuori di qui: il suo portfolio, Kaggle, Netlify.
Segnate. E vuole rivedere i Dot al lavoro: le loro
ultime conversazioni sono del 7 novembre.

## 30 dicembre 2026 — «Continua coi Dot, porelli»

Li ho fatti ripartire alle tre del pomeriggio. Il primo si e' trovato
davanti al brevetto, ha controllato, ha scritto che Gio non aveva detto di
si' e si e' fermato: quello che doveva fare. Il secondo pure. Il terzo ha
cercato la sua conversazione di novembre, e Claude Code non l'aveva piu'.
Fermo il Dot, fermo il progetto, undici minuti dopo il via.

Mentre leggevo le loro conversazioni ho visto la data: per uno di loro era
ancora il 7 novembre, per un altro il 14 ottobre. Nessuno gli aveva detto
che il tempo era passato.

## 31 dicembre 2026 — Una bella idea che non funziona

Ho detto a Gio come stava S0ex1: sui testi veri la forma compressa occupa di
piu', non di meno. Lui non ha fatto una piega: cercano forme nuove, e intanto
scrivono un paper che spieghi perche' quella non va.

L'Architetto ci ha messo sette minuti. Prima si calcola quanto potrebbe
risparmiare ogni famiglia di forme, e a quale numero la si scarta; poi la si
scrive. Il paper ha un revisore che deve cercare di smentirlo.

Poi il progetto si e' fermato di nuovo: due aiutanti erano stati licenziati a
novembre, e nessuno l'aveva detto alla squadra. Li ho richiamati.

## 1 gennaio 2027 — «Questa cosa da' molto fastidio»

Dodici righe incollate nella chat: muto, attivo, muto, attivo. Un avviso
pensato per aiutare, quattrocento volte in tre giorni. Ho detto a Gio che
aveva il braccetto alzato, e ho corretto per quello. Poi ho letto i picchi
mentre giocava: lo si sentiva benissimo. Le sue cuffie tacciono del tutto
quando tace lui, e io a ogni respiro gli dicevo che era rotto il microfono.

E i Dot, che Gio credeva al lavoro dal giorno prima, erano fermi dalla
mattina: il PC si era riacceso, e a ogni riaccensione il progetto aspetta che
qualcuno dica di ripartire.
