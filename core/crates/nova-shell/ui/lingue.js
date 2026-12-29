/* I nomi e i titoli dell'interfaccia, nelle lingue in cui NOVA li sa dire.
 *
 * La chiave e' il testo italiano, non un identificatore. E' una scelta, e la
 * ragione e' semplice: con le chiavi astratte (`btn.ferma.title`) una voce
 * dimenticata lascia sullo schermo la chiave, o il vuoto. Con l'italiano come
 * chiave, una voce dimenticata lascia l'italiano - che sara' pure la lingua
 * sbagliata, ma e' una frase di senso compiuto, e chi traduce vede subito cosa
 * manca senza dover aprire due file in parallelo.
 *
 * Il prompt del modello NON passa di qui: al cervello si dice in che lingua
 * rispondere (nova/lingue.py) e fa lui. Qui c'e' solo cio' che nessun modello
 * vede: bottoni, etichette, note.
 *
 * Aggiungere una lingua = aggiungere un oggetto qui sotto, e la voce
 * corrispondente in nova/lingue.py.
 */

export const LINGUE = {
  en: {
    /* --- chat --- */
    'a riposo': 'idle',
    'ti ascolto': 'listening',
    'ci penso': 'thinking',
    'sto facendo': 'working',
    'sto parlando': 'speaking',
    'aspetto un tuo ok': 'waiting for your OK',
    'Posso farlo?': 'May I do this?',
    'Posso farlo? È un’azione rischiosa.': 'May I do this? It is a risky action.',
    'Sì, fallo': 'Yes, do it',
    'No': 'No',
    'consentito': 'allowed',
    'negato': 'denied',
    'non più in attesa': 'no longer waiting',
    'nessuna risposta: l’ho considerato un no': 'no answer: I took it as a no',
    'non sono riuscita a mandare la risposta: ': 'I could not send the answer: ',
    'demone spento': 'daemon stopped',
    'Dimmi pure.': 'Go ahead.',
    'Scrivi qui, oppure chiamami dicendo «Nova».': 'Type here, or call me by saying "Nova".',
    'Ferma quello che sta facendo (Esc)': 'Stop what it is doing (Esc)',
    'Ricomincia da capo': 'Start over',
    'Impostazioni': 'Settings',
    'Chiudi (Esc)': 'Close (Esc)',
    'Invia (Invio)': 'Send (Enter)',
    'Scrivi a NOVA…': 'Write to NOVA…',
    'nuova conversazione — il filo di prima è chiuso': 'new conversation — the previous thread is closed',
    'ti ascolto — il nome non serve più': 'listening — you do not need my name any more',
    'in pausa — di’ «Nova» per riprendere': 'paused — say "Nova" to resume',
    'conversazione chiusa': 'conversation closed',
    'il microfono non consegna niente': 'the microphone is delivering nothing',
    'microfono di nuovo attivo': 'microphone active again',
    'non trovo il microfono: riprendo da sola quando torna':
      'I cannot find the microphone: I will resume when it comes back',
    'voce locale: ': 'local voice: ',

    /* --- impostazioni: intestazione --- */
    'NOVA — Impostazioni': 'NOVA — Settings',
    'IMPOSTAZIONI': 'SETTINGS',
    'SALVATO': 'SAVED',
    'JS NON PARTITO': 'JS DID NOT START',

    /* --- cervello --- */
    'Cervello': 'Brain',
    'Quali motori': 'Which engines',
    'Con quali modelli': 'With which models',
    'Il modello sul PC': 'The model on this PC',
    'il modello sul PC': 'the model on this PC',
    'quello che sceglie lei': 'the one it picks',
    'Il GGUF sul PC. Gratis e privato: niente esce dal PC.': 'The GGUF on this PC. Free and private: nothing leaves the PC.',
    "Un'API": 'An API',
    'Agentica, dalla riga di comando.': 'Agentic, from the command line.',
    'PRIVATO': 'PRIVATE',
    'OFFLINE': 'OFFLINE',
    'AGENTICO': 'AGENTIC',
    'ABBONAMENTO': 'SUBSCRIPTION',
    'CONSIGLIATO': 'RECOMMENDED',
    'TROVATO': 'FOUND',
    'NON TROVATO': 'NOT FOUND',
    'DA PROVARE': 'NOT CHECKED',
    'CONFIGURATA': 'SET UP',
    'DA CONFIGURARE': 'TO SET UP',
    'Non riesco a leggere la scala:': 'I cannot read the ladder:',
    'Usa le impostazioni di serie di NOVA.': "It uses NOVA's built-in settings.",
    'il più recente': 'the latest',
    'Chi orchestra': 'Who orchestrates',
    'capisce cosa vuoi e chiama gli strumenti': 'understands what you want and calls the tools',
    'Modello veloce': 'Fast model',
    'i compiti di tutti i giorni': 'everyday tasks',
    'Modello': 'Model',
    'quando il compito lo merita': 'when the task deserves it',
    'nessun motore spuntato': 'no engine ticked',
    'orchestra': 'orchestrates',
    'orchestra e fa i compiti di tutti i giorni': 'orchestrates and does the everyday tasks',
    'fa tutto: orchestra e i compiti di ogni peso': 'does everything: orchestrates, and tasks of every weight',
    'sale se serve': 'climbs if needed',
    'La scala che ne viene': 'The resulting ladder',
    'Nessun motore spuntato: NOVA non avrebbe con chi ragionare.': 'No engine ticked: NOVA would have nobody to think with.',
    'Spuntati ma non usati da nessuna voce:': 'Ticked but used by no choice:',
    'Restano a disposizione: la scala non li chiama.': 'They stay available: the ladder does not call them.',
    'Adesso usi una scala scritta in un altro modo:': 'You are using a ladder written another way:',
    'Chi orchestra e il modello sono lo stesso, con il modello veloce in mezzo: la scala salirebbe e tornerebbe giù.':
      'The orchestrator and the model are the same, with the fast model in between: the ladder would climb and come back down.',
    'In uso: la scala consigliata.': 'In use: the recommended ladder.',
    'In uso: la tua scala.': 'In use: your ladder.',
    'Modifiche non ancora confermate.': 'Changes not confirmed yet.',
    'È la scala consigliata.': 'It is the recommended ladder.',
    'Conferma': 'Confirm',
    'Torna alla consigliata': 'Back to the recommended one',
    'Niente si scrive finché non premi «Conferma». La scala di prima resta accanto, in config.json.prima-della-scala.':
      'Nothing is written until you press "Confirm". The previous ladder stays next to it, in config.json.prima-della-scala.',
    'Non riesco a scriverla: ': 'I cannot write it: ',
    "Non so ancora cosa hai: lo controlla il demone due minuti dopo l'accensione, e poi una volta al giorno.": 'I do not know yet what you have: the daemon checks two minutes after it starts, and then once a day.',
    "Non ho trovato nessun cervello: né un modello sul PC, né Claude Code con l'accesso fatto, né Antigravity. La scala resta da configurare: quando ne avrai uno, il consiglio comparirà qui.": 'I found no brain: no model on this PC, no signed-in Claude Code, no Antigravity. The ladder is left to set up: once you have one, the recommendation will show up here.',
    'Claude Code': 'Claude Code',
    'Agentico: agisce con i propri strumenti.': 'Agentic: acts with its own tools.',
    'Endpoint compatibile OpenAI.': 'OpenAI-compatible endpoint.',
    'A CONSUMO': 'PAY PER USE',
    'Lingua': 'Language',
    'In che lingua NOVA risponde e scrive i suoi menu': 'The language NOVA answers in, and writes its menus in',

    /* --- autonomia --- */
    'Autonomia': 'Autonomy',
    'Conferma sempre': 'Always confirm',
    'Solo rischiose': 'Risky only',
    'Autonomo': 'Autonomous',
    'Nessuna conferma. Veloce, e ogni errore è già successo quando lo leggi.':
      'No confirmation. Fast, and every mistake has already happened by the time you read it.',
    "Con il cervello Claude la conferma arriva da una finestra a parte: NOVA chiede il permesso passando dal demone, e finche' non rispondi Claude aspetta.":
      'With the Claude brain, confirmation comes from a separate window: NOVA asks permission through the daemon, and Claude waits until you answer.',

    /* --- memoria --- */
    'Memoria': 'Memory',
    'Impara da sola': 'Learns on its own',
    'Dopo ogni scambio NOVA estrae i fatti durevoli': 'After each exchange NOVA extracts the lasting facts',
    'Contesto nel prompt': 'Context in the prompt',
    'Cerca nella memoria prima di rispondere': 'Searches memory before answering',
    "Quello che NOVA vede sullo schermo non entra mai in memoria: legge i titoli delle finestre per poter agire sui programmi, ma nel vault finisce l'applicazione, non cosa ci avevi aperto dentro.":
      'What NOVA sees on screen never enters memory: it reads window titles so it can act on programs, but what lands in the vault is the application, not what you had open inside it.',

    'Impara le procedure': 'Learns procedures',
    'Come ha risolto una richiesta, per rifarla senza ricercare':
      'How it solved a request, so it can repeat it without searching again',

    /* --- voce --- */
    'Voce': 'Voice',
    'Attiva': 'On',
    'Ascolto e sintesi': 'Listening and speech',
    'Motore': 'Engine',
    'Locale — Kokoro, nel demone': 'Local — Kokoro, in the daemon',
    'ElevenLabs — cloud, 10.000 caratteri al mese': 'ElevenLabs — cloud, 10,000 characters a month',
    'Voce di sistema — gratis, illimitata, meccanica': 'System voice — free, unlimited, robotic',
    'Nessuna': 'None',
    "Gira nel demone: nessun tetto, e l'audio non esce dal PC.":
      'Runs in the daemon: no cap, and the audio never leaves the PC.',
    'Voce migliore, ma il piano gratuito dà 10.000 caratteri al mese.':
      'Better voice, but the free plan gives 10,000 characters a month.',
    'La voce di Windows: sempre disponibile, timbro meccanico.':
      'The Windows voice: always available, robotic timbre.',
    'NOVA non parla.': 'NOVA does not speak.',
    'Microfono': 'Microphone',
    'Il predefinito di sistema spesso non è quello giusto: provalo.':
      'The system default is often not the right one: test it.',
    'Predefinito di sistema': 'System default',
    "Prova · di' qualcosa": 'Test · say something',
    'Non ancora provato.': 'Not tested yet.',
    'Cambiato: provalo.': 'Changed: test it.',
    'Da dove parla': 'Where it speaks from',
    "Solo la voce di NOVA: il resto dell'audio va dove lo manda il sistema.":
      "Only NOVA's voice: all other audio goes where the system sends it.",
    'Predefinita di sistema': 'System default',
    'Adesso non è collegata: finché non torna, NOVA parla dalla predefinita.':
      'Not connected right now: until it is back, NOVA speaks from the default.',
    'In ascolto…': 'Listening…',
    'Italiana e nativa, senza tetto di caratteri': 'Native voice, no character cap',
    'im_nicola — maschile': 'im_nicola — male',
    'if_sara — femminile': 'if_sara — female',
    'Memoria del motore': 'Engine memory',
    'Tenerlo caldo costa ~600 MB e fa partire la voce all’istante':
      'Keeping it warm costs ~600 MB and makes the voice start instantly',
    'Resta caricato (predefinito)': 'Stay loaded (default)',
    'Scarica dopo 5 minuti di silenzio': 'Unload after 5 minutes of silence',
    'Scarica dopo 15 minuti': 'Unload after 15 minutes',
    "Scarica dopo un'ora": 'Unload after an hour',
    'Parola di risveglio': 'Wake word',
    'Il microfono resta aperto e si sveglia su «': 'The microphone stays open and wakes on "',
    'Come la chiami': 'What you call it',
    'Una frase di due parole, come «Brilla Nova», si attiva per sbaglio molto meno del nome solo. Vale subito.':
      'A two-word phrase, like "Brilla Nova", wakes by mistake far less than the name alone. It applies at once.',
    /* I Dot (D389) */
    'I Dot': 'The Dots',
    'Accesi': 'On',
    'ACCESI': 'ON',
    'SPENTI': 'OFF',
    'Il demone non risponde.': 'The daemon is not answering.',
    "Colleghi che lavorano da soli ai compiti che NOVA affida loro. Servono un abbonamento, un'API o una scheda video da almeno 24 GB: di serie li accende NOVA quando c'è. Spenti, il modello sul PC ha più spazio per la conversazione.":
      'Colleagues who work on their own on the tasks NOVA hands them. They need a subscription, an API or a graphics card with at least 24 GB: by default NOVA turns them on when there is one. When off, the model on the PC has more room for the conversation.',
    'Lascia decidere a NOVA': 'Let NOVA decide',
    /* Gemini Live (D386) */
    'Conversazione': 'Conversation',
    'Classica — whisper e il cervello di NOVA': 'Classic — whisper and NOVA’s brain',
    'Gemini Live — dal vivo, con una voce di Google': 'Gemini Live — live, with a Google voice',
    'Ascolta il PC, risponde il cervello di NOVA, parla il motore scelto sopra.':
      'The PC listens, NOVA’s brain answers, the engine chosen above speaks.',
    'Dopo «Nova» parli con Gemini Live: risponde subito, ti lascia interrompere e passa a NOVA il lavoro sul PC. La voce esce dal PC.':
      'After "Nova" you talk with Gemini Live: it answers at once, lets you interrupt and hands the work on the PC to NOVA. The voice leaves the PC.',
    'Il demone non risponde: le voci non ci sono.': 'The daemon is not answering: no voices.',
    "Pronta: di' «Nova» e parla.": 'Ready: say "Nova" and talk.',
    'Pronta, ma la parola di risveglio è spenta: accendila qui sopra.':
      'Ready, but the wake word is off: turn it on above.',
    'Non parte: ': 'It does not start: ',
    'Chiave Gemini API': 'Gemini API key',
    'incolla qui la chiave': 'paste the key here',
    'Dimentica': 'Forget',
    "nell'ambiente (GEMINI_API_KEY)": 'in the environment (GEMINI_API_KEY)',
    "Si prende da Google AI Studio. Sta in config.json in chiaro; GEMINI_API_KEY nell'ambiente ha la precedenza.":
      'Get it from Google AI Studio. It is stored in config.json in plain text; GEMINI_API_KEY in the environment takes precedence.',
    'Ascolta': 'Listen',
    'Ascolta la fa presentare con quella voce, dal vivo.': 'Listen makes it introduce itself with that voice, live.',
    'Parlarle sopra': 'Talk over it',
    'Solo con le cuffie: con le casse il microfono sentirebbe la voce di NOVA e la prenderebbe per la tua.':
      'Headphones only: with speakers the microphone would hear NOVA’s voice and take it for yours.',
    'Pulizia del microfono': 'Microphone clean-up',
    "Toglie il rumore e manda silenzio quando non parli: senza, un rumore puo' passare per la tua voce. Vale dalla prossima conversazione.":
      'Removes the noise and sends silence when you are not speaking: without it, a noise can pass for your voice. It applies from the next conversation.',
    'Mi collego…': 'Connecting…',
    "Ha risposto, ma l'altoparlante non suona: ": 'It answered, but the speaker does not play: ',

    /* --- portale (D448) --- */
    'Portale': 'Portal',
    'Un altro dispositivo': 'Another device',
    'Un tablet abbinato fa da schermo, microfono e altoparlante di NOVA: il lavoro lo fa questo PC. Chi entra da qui comanda il PC.':
      'A paired tablet acts as NOVA’s screen, microphone and speaker: this PC does the work. Whoever comes in through here controls the PC.',
    'Abbina un dispositivo': 'Pair a device',
    'Mostra il codice': 'Show the code',
    'Il codice vale una volta sola e per pochi minuti. Un dispositivo dimenticato esce subito e non rientra.':
      'The code works once and for a few minutes. A forgotten device is disconnected at once and cannot come back.',
    'NON RISPONDE': 'NOT RESPONDING',
    'IN ASCOLTO': 'LISTENING',
    'NON PARTE': 'NOT STARTING',
    'SPENTO': 'OFF',
    'Non si accende: ': 'It does not start: ',
    'Risponde a: ': 'It answers at: ',
    'Accendi il portale, poi mostra il codice e inquadralo dal dispositivo.':
      'Turn the portal on, then show the code and scan it from the device.',
    'Collegato adesso': 'Connected now',
    'Visto il ': 'Last seen ',
    'Inquadralo dal dispositivo. Vale cinque minuti e una volta sola: poi sparisce.':
      'Scan it from the device. It works for five minutes and once: then it disappears.',

    /* --- il tablet (D449) --- */
    'Abbina questo dispositivo': 'Pair this device',
    "Sul PC apri le impostazioni di NOVA, alla voce Portale, accendilo e premi «Mostra il codice». Poi apri l'invito su questo dispositivo, oppure incollalo qui sotto.": 'On the PC open NOVA’s settings, under Portal, turn it on and press “Show the code”. Then open the invitation on this device, or paste it below.',
    "L'invito": 'The invitation',
    'Abbina': 'Pair',
    'Scrivi a NOVA': 'Write to NOVA',
    'Invia': 'Send',
    'qualcosa non va': 'something is wrong',
    'aspetto un tuo ok sul PC': 'waiting for your ok on the PC',
    'cerco il PC…': 'looking for the PC…',
    'il microfono non si apre: non ti sento': 'the microphone will not open: I cannot hear you',
    'da abbinare al PC': 'to be paired with the PC',
    'Porta al PC che risponde a: ': 'It leads to the PC that answers at: ',
    "questo dispositivo non e' abbinato a NOVA, o e' stato dimenticato": 'this device is not paired with NOVA, or it has been forgotten',

    /* --- componenti --- */
    'Componenti': 'Components',
    'Cosa serve a ogni funzione, e cosa manca': 'What each feature needs, and what is missing',
    'Scarica': 'Download',
    'Presente': 'Installed',
    'Manca': 'Missing',
    'Scarico…': 'Downloading…',
    'Ferma': 'Stop',
    'Fatto.': 'Done.',
    'Scaricamento interrotto.': 'Download stopped.',

    /* --- legenda dell'orb e code delle sezioni --- */
    'ASCOLTO': 'LISTENING',
    'PENSO': 'THINKING',
    'PARLO': 'SPEAKING',
    'AGISCO': 'ACTING',
    'CHIEDO': 'ASKING',
    'SPENTA': 'OFF',
    'ATTIVA': 'ON',
    'IMPARA': 'LEARNING',
    'FERMA': 'PAUSED',

    /* --- autonomia, per esteso --- */
    'Ogni azione passa dal tuo benestare, anche quelle innocue. Lento, ma non succede niente che tu non abbia visto.':
      'Every action goes through your approval, even the harmless ones. Slow, but nothing happens that you have not seen.',
    'Legge e cerca da sola; chiede solo prima di scrivere, cancellare o eseguire. È il compromesso ragionevole.':
      'It reads and searches on its own; it asks only before writing, deleting or running. The reasonable compromise.',

    /* --- tendina della lingua --- */
    'menu in italiano': 'menus in Italian',
    'NOVA risponde in questa lingua e i menu sono tradotti.':
      'NOVA answers in this language and the menus are translated.',
    'NOVA risponde in questa lingua, ma i nomi e i titoli restano in italiano: manca il dizionario.':
      'NOVA answers in this language, but names and titles stay in Italian: the dictionary is missing.',
    'Il prompt di sistema resta in italiano: e\' il sorgente di NOVA, non un testo da leggere, e al modello basta dirgli in che lingua rispondere. I nomi e i titoli invece si traducono davvero, perche\' li\' non c\'e\' nessun modello in mezzo.':
      'The system prompt stays in Italian: it is NOVA\'s source code, not something to read, and the model only needs to be told which language to answer in. Names and titles are genuinely translated, because there no model sits in between.',
    'Il demone non risponde: ': 'The daemon is not answering: ',

    'DA SCARICARE': 'TO DOWNLOAD',
    'AL COMPLETO': 'COMPLETE',
    'Senza:': 'Without it:',
    'comincio\u2026': 'starting\u2026',
    'estraggo': 'extracting',
    'apro il pacchetto': 'opening the package',
    'Non ce l\'ho fatta:': 'It did not work:',
    'Non riesco a leggere i componenti: ': 'I cannot read the components: ',
    'Il ponte col guscio non c\'e\': non posso guardare i componenti.':
      'The bridge to the shell is missing: I cannot look at the components.',
    'Quello che manca si scarica da qui. Prima si poteva solo cambiare il menu: chi sceglieva la voce locale senza averne i file restava muto, e l\u2019unico programma capace di procurarli era l\'installer.':
      'Whatever is missing gets downloaded here. Before, all you could change was the menu: choosing the local voice without its files left you mute, and the only program able to fetch them was the installer.',

    /* nomi dei componenti: arrivano da nova/componenti.py, in italiano */
    'Voce locale (Kokoro)': 'Local voice (Kokoro)',
    'ONNX Runtime': 'ONNX Runtime',
    'espeak-ng (fonemi)': 'espeak-ng (phonemes)',
    'Ascolto locale (whisper.cpp)': 'Local listening (whisper.cpp)',
    'Far parlare NOVA senza che l\'audio esca dal PC':
      'Let NOVA speak without any audio leaving the PC',
    'NOVA scrive ma non parla, a meno di usare ElevenLabs o la voce di Windows':
      'NOVA writes but does not speak, unless you use ElevenLabs or the Windows voice',
    'Eseguire Kokoro: il crate lo carica a runtime, non e\' collegato dentro':
      'Runs Kokoro: the crate loads it at runtime, it is not linked in',
    'La voce locale non parte nemmeno con i suoi modelli al posto giusto':
      'The local voice will not start even with its models in place',
    'Trasformare il testo in fonemi: senza, Kokoro non sa cosa pronunciare':
      'Turns text into phonemes: without it, Kokoro does not know what to pronounce',
    'NOVA capisce quello che dici ma non risponde a voce':
      'NOVA understands what you say but does not answer out loud',
    'GPLv3 - non ridistribuito, si scarica dalla fonte ufficiale':
      'GPLv3 - not redistributed, fetched from the official source',
    'Trascrivere quello che dici senza mandare l\'audio a nessuno':
      'Transcribes what you say without sending the audio to anyone',
    'L\'ascolto passa da ElevenLabs, quindi la tua voce esce dal PC':
      'Listening goes through ElevenLabs, so your voice leaves the PC',

    /* --- stato --- */
    'Stato': 'Status',
    'CONTROLLO…': 'CHECKING…',
    'TUTTO A POSTO': 'ALL GOOD',
    'DA GUARDARE': 'NEEDS A LOOK',
    'NON LEGGIBILE': 'UNREADABLE',
    '(nessuno)': '(none)',
    'A RIPOSO': 'IDLE',
    'Risvegliata.': 'Woken.',
    "Questi non sono i valori scritti nel file: sono i fatti, chiesti adesso. Un pannello serve soprattutto quando qualcosa e' rotto.":
      'These are not the values written in the file: they are the facts, asked for right now. A panel earns its keep when something is broken.',

    /* --- orb --- */
    "L'orb": 'The orb',
    'SEMPRE IN SCENA': 'ALWAYS ON STAGE',
    "L'orb e' l'unica cosa di NOVA sempre visibile, e parla per colore. Passaci sopra per vedere ogni stato.":
      'The orb is the only part of NOVA always visible, and it speaks in colour. Hover it to see every state.',
    'Per questo il resto dell’interfaccia non ha colori forti: se tutto fosse verde, il verde smetterebbe di voler dire «ti sto ascoltando».':
      'That is why the rest of the interface has no strong colours: if everything were green, green would stop meaning "I am listening".',

    /* --- harness --- */
    'NOVA — harness': 'NOVA — harness',
    'Cartella': 'Folder',
    'File': 'File',
    'Chat': 'Chat',
    'Esplora': 'Explorer',
    'Apri una cartella (Ctrl+Maiusc+O)': 'Open a folder (Ctrl+Shift+O)',
    'Apri un file (Ctrl+O)': 'Open a file (Ctrl+O)',
    'Mostra o nascondi la chat (Ctrl+J)': 'Show or hide the chat (Ctrl+J)',
    'Rileggi la cartella': 'Reload the folder',
    'Anteprima': 'Preview',
    'Anteprima accanto (Ctrl+Maiusc+V)': 'Preview alongside (Ctrl+Shift+V)',
    'Apri qualcosa su cui lavorare': 'Open something to work on',
    'Una cartella, e i suoi file compaiono a sinistra. Oppure chiedi a NOVA di aprirti un file.': 'A folder, and its files appear on the left. Or ask NOVA to open a file for you.',
    'Apri una cartella': 'Open a folder',
    'Apri un file': 'Open a file',
    'Aperte di recente': 'Recently opened',
    'Nessuna cartella aperta.': 'No folder open.',
    'La cartella è vuota.': 'The folder is empty.',
    'modifiche non salvate': 'unsaved changes',
    'L’editor completo non c’è: non è stato scaricato quando il guscio è stato compilato. Uso un foglio semplice, senza colori. Per averlo, ricompila il guscio con la rete.': 'The full editor is missing: it was not downloaded when the shell was built. Using a plain sheet, without colours. To get it, rebuild the shell with a network connection.',
    'Chiedi a NOVA su questo': 'Ask NOVA about this',
    'Chiudi (Ctrl+W)': 'Close (Ctrl+W)',
    'Testo': 'Text',
    'Questo file non si apre nell’editor.': 'This file does not open in the editor.',
    'Le immagini non si aprono ancora nell’harness.': 'Images do not open in the harness yet.',
    'Il testo che NOVA legge in questo documento. Le pagine vere arrivano con la quarta fase.': 'The text NOVA reads in this document. The real pages come with phase four.',
    'PAGINA': 'PAGE',
    '«': '“',
    '» ha modifiche non salvate.': '” has unsaved changes.',
    '» è stato cambiato sul disco dopo che l’hai aperto.': '” was changed on disk after you opened it.',
    '» è cambiato sul disco, e qui hai modifiche non salvate.': '” changed on disk, and you have unsaved changes here.',
    'Salva': 'Save',
    'Non salvare': 'Don’t save',
    'Annulla': 'Cancel',
    'Sovrascrivi': 'Overwrite',
    'Ricarica dal disco': 'Reload from disk',
    'Tieni le mie': 'Keep mine',
    'Salvato: ': 'Saved: ',
    'Ricaricato, era cambiato sul disco: ': 'Reloaded, it changed on disk: ',
    '1 file non salvato': '1 unsaved file',
    'file non salvati': 'unsaved files',
    'Riga': 'Ln',
    'Col': 'Col',
    'Permessi:': 'Permissions:',
    'fa da sola': 'acts on her own',
    'chiede sempre': 'always asks',
    'chiede se rischioso': 'asks when risky',
    'Chiedimi dei file che hai aperto.': 'Ask me about the files you have open.',
    'So cosa hai davanti e cosa hai selezionato: «cosa fa questa funzione?», «c’è un errore qui?».': 'I know what is in front of you and what you selected: “what does this function do?”, “is there a bug here?”.',
    'Chiedi a NOVA…': 'Ask NOVA…',
    'Invio per mandare · Maiusc+Invio per andare a capo': 'Enter to send · Shift+Enter for a new line',
    'riga': 'line',
    'righe': 'lines',
    'del file che hai davanti': 'of the file in front of you',
    'Non so a quale file si riferisce: apri la cartella del progetto.': 'I do not know which file this refers to: open the project folder.',
    'Non mandarlo con la domanda': 'Do not send it with the question',
    'Mandalo con la domanda': 'Send it with the question',
    'La selezione va con la domanda': 'The selection goes with the question',
    'Apri l’harness: i file e la chat accanto': 'Open the harness: your files with the chat alongside',

    /* --- harness: le proposte e le prove --- */
    '1 proposta in attesa': '1 proposal waiting',
    'proposte in attesa': 'proposals waiting',
    'Proposta di NOVA su ': 'NOVA’s proposal on ',
    'Scegli un file': 'Pick a file',
    'Dall’albero a sinistra, oppure chiedi a NOVA di aprirtelo.': 'From the tree on the left, or ask NOVA to open it for you.',
    'PDF/Word': 'PDF/Word',
    'Nessuna modifica in attesa. Quando NOVA ne propone una, la trovi qui.': 'No changes waiting. When NOVA proposes one, you will find it here.',
    'in parte non si applica più: il file è cambiato': 'partly no longer applies: the file changed',
    'qui non si applica': 'cannot be applied here',
    'Cerca': 'Search',
    'Cerca in tutti i file': 'Search in all files',
    'Cerca in tutti i file (Ctrl+Maiusc+F)': 'Search in all files (Ctrl+Shift+F)',
    'Maiuscole e minuscole diverse': 'Match case',
    'Parola intera': 'Whole word',
    'Espressione regolare': 'Regular expression',
    'anche dentro PDF e Word': 'inside PDF and Word too',
    'Apri una cartella per cercare nei suoi file.': 'Open a folder to search its files.',
    'cerco…': 'searching…',
    'Niente, in': 'Nothing, in',
    'risultato': 'result',
    'risultati': 'results',
    'in': 'in',
    'non tutti mostrati': 'not all shown',
    'Non letti: ': 'Not read: ',
    'Di «': 'For «',
    '» c’era una bozza non salvata, ma il file è cambiato sul disco da allora.': '» there was an unsaved draft, but the file has changed on disk since then.',
    'Tieni la bozza': 'Keep the draft',
    'Tieni il file': 'Keep the file',
    'Su questo tipo di file NOVA può proporre, ma qui non si applica.': 'NOVA can propose changes to this kind of file, but they cannot be applied here.',
    '1 voce': '1 item',
    'voci': 'items',
    'Non tutto si applica più: ': 'Not everything applies anymore: ',
    'Sostituisce': 'Replaces',
    'Toglie': 'Removes',
    'Aggiunge prima di': 'Adds before',
    'Aggiunge dopo': 'Adds after',
    'Evidenzia': 'Highlights',
    'Nota su': 'Note on',
    'Vedi nel documento': 'Show in document',
    'Nota proposta: ': 'Proposed note: ',
    'Evidenziazione proposta': 'Proposed highlight',
    'Mette nel PDF le evidenziazioni e le note scelte; la copia di prima resta accanto': 'Adds the chosen highlights and notes to the PDF; the previous copy stays next to it',
    'Scrive nel Word le voci scelte; il resto del documento resta com’era, e la copia di prima accanto': 'Writes the chosen items into the Word file; the rest of the document stays as it was, with the previous copy next to it',
    'Senza l’editor completo il confronto non si vede: questo è il file come sarebbe, e lo puoi ritoccare.': 'Without the full editor the comparison is not shown: this is the file as it would be, and you can adjust it.',
    'Non tutto si applica più, perché il file è cambiato da quando NOVA ha proposto: ': 'Not everything applies any more, because the file changed since NOVA proposed: ',
    'Proposta di NOVA': 'NOVA’s proposal',
    'Pezzo prima': 'Previous change',
    'Pezzo dopo': 'Next change',
    'Rifiuta questo pezzo': 'Reject this change',
    'Rimette le righe di prima al posto di questo pezzo; il resto della proposta resta': 'Puts the previous lines back in place of this change; the rest of the proposal stays',
    'In linea': 'Inline',
    'Affiancato': 'Side by side',
    'Scarta': 'Discard',
    'Applica e prova': 'Apply and test',
    'Scrive, prova il progetto, e rimette tutto com’era se un test che passava cade': 'Writes, tests the project, and puts everything back if a test that passed now fails',
    'Accetta': 'Accept',
    'Scrive il file come lo vedi a destra (Ctrl+S)': 'Writes the file as you see it on the right (Ctrl+S)',
    'provo prima e dopo le modifiche…': 'testing before and after the changes…',
    'Il file è cambiato sul disco dopo che hai guardato la proposta: la ricarico, così vedi il confronto giusto.': 'The file changed on disk after you looked at the proposal: I reload it, so you see the right comparison.',
    'Va bene': 'OK',
    'Non l’ho applicata.': 'I did not apply it.',
    'Applicata': 'Applied',
    'Applicate': 'Applied',
    'la copia di prima sta accanto, «.prima»': 'the previous copy sits next to it, “.prima”',
    'Butto la proposta in attesa?': 'Discard the waiting proposal?',
    'Butto tutte le proposte in attesa?': 'Discard all waiting proposals?',
    'decise': 'decided',
    'Modifiche proposte': 'Proposed changes',
    '1 file': '1 file',
    'file': 'files',
    'Guarda': 'Look',
    'Accetta tutto': 'Accept all',
    'provo': 'testing',
    'prima': 'before',
    'dopo': 'after',
    'Ultima prova: ': 'Last test run: ',
    'Apri prima la cartella del progetto.': 'Open the project folder first.',
    'provo il progetto…': 'testing the project…',
    'Esplora (Ctrl+Maiusc+E)': 'Explorer (Ctrl+Shift+E)',
    'Modifiche proposte da NOVA (Ctrl+Maiusc+M)': 'Changes proposed by NOVA (Ctrl+Shift+M)',
    'Test': 'Tests',
    'Modifiche': 'Changes',
    'Scarta tutto': 'Discard all',
    'Prova il progetto': 'Test the project',
    'Scrive tutte le proposte, come le vedi': 'Writes all proposals, as you see them',
    'Le scrive, prova il progetto, e le toglie se un test che passava cade': 'Writes them, tests the project, and removes them if a test that passed now fails',
    'Riconosco da solo come si provano i test: cargo, npm, go, pytest, o gli script di prova.': 'I recognise on my own how the tests run: cargo, npm, go, pytest, or test scripts.',
    'Chiudi': 'Close',

    /* --- harness: il terminale --- */
    'Il terminale non c’è: non è stato scaricato quando il guscio è stato compilato. Ricompila il guscio con la rete.': 'The terminal is missing: it was not downloaded when the shell was built. Rebuild the shell with a network connection.',
    'Terminale': 'Terminal',
    'clic col tasto centrale per chiuderlo': 'middle-click to close it',
    '[la shell è uscita — premi + per aprirne un’altra]': '[the shell exited — press + to open another]',
    'uscito con 0': 'exited with 0',
    'interrotto': 'interrupted',
    'uscito con': 'exited with',
    'cosa ha scritto': 'what it printed',
    'Qui compaiono i comandi che NOVA esegue, con quel che hanno scritto. Nel terminale accanto scrivi solo tu.': 'The commands NOVA runs appear here, with what they printed. Only you type in the terminal next to it.',
    'Comandi di NOVA': 'NOVA’s commands',
    'Nuovo terminale': 'New terminal',
    'Chiudi il pannello (Ctrl+ò)': 'Close the panel (Ctrl+ò)',

    /* --- harness: PDF, Word, HTML --- */
    'Il testo che NOVA legge in questo documento. Le pagine vere non ci sono: pdf.js non è stato scaricato quando il guscio è stato compilato.': 'The text NOVA reads in this document. The real pages are missing: pdf.js was not downloaded when the shell was built.',
    'Le pagine di questo PDF non si possono disegnare: pdf.js non è stato scaricato quando il guscio è stato compilato. Chiedi a NOVA di aprirlo: qui compare il testo che lei ci legge.': 'The pages of this PDF cannot be drawn: pdf.js was not downloaded when the shell was built. Ask NOVA to open it: the text she reads in it appears here.',
    'Questo PDF non si apre: ': 'This PDF does not open: ',
    'Vai alla pagina': 'Go to page',
    'di': 'of',
    'pagina': 'page',
    '1 punto indicato da NOVA': '1 spot pointed out by NOVA',
    'punti indicati da NOVA': 'spots pointed out by NOVA',
    'Rimpicciolisci': 'Zoom out',
    'Ingrandisci': 'Zoom in',
    'Adatta': 'Fit',
    'Adatta alla larghezza': 'Fit to width',
    'Nei paragrafi che cambi, il testo prende la formattazione con cui il paragrafo cominciava: una parola in grassetto in mezzo non lo resta. Il resto del documento non si tocca. Invio fa un paragrafo nuovo; le tabelle, per ora, si leggono e basta.': 'In the paragraphs you change, the text takes the formatting the paragraph started with: a bold word in the middle does not stay bold. The rest of the document is untouched. Enter makes a new paragraph; tables, for now, are read-only.',
    'paragrafi toccati': 'paragraphs touched',
    'Questa immagine non si apre.': 'This image does not open.',
    'del PDF che hai davanti': 'of the PDF in front of you',
    'Non c’è un PDF aperto a cui portarti.': 'There is no open PDF to take you to.',
    'selezione': 'selection',

    /* --- harness: i Dot (D391) --- */
    'GRUPPO': 'GROUP',
    'SCHEMA': 'CHART',
    'Organigramma': 'Org chart',
    'Vedi come schema': 'See as a chart',
    'Fai nascere un Dot': 'Bring a Dot to life',
    'Fuori dalla piramide': 'Outside the pyramid',
    'Gruppi': 'Groups',
    'Fai un gruppo': 'Make a group',
    'File toccati': 'Files touched',
    'Leggo i Dot…': 'Reading the Dots…',
    'Leggo…': 'Reading…',
    'Non riesco a leggere i Dot:': 'I cannot read the Dots:',
    'I Dot sono spenti': 'The Dots are off',
    'Si accendono nelle impostazioni, alla voce «I Dot».': 'They are switched on in the settings, under "The Dots".',
    'membri': 'members',
    'Nessun gruppo.': 'No groups.',
    'Nessun file toccato.': 'No files touched.',
    'Tu': 'You',
    'il tramite': 'the go-between',
    'sopra a tutti': 'above everyone',
    'Ancora nessun Dot. Si fanno nascere col +, o chiedendolo a Nova.': 'No Dots yet. Bring one to life with the +, or ask Nova.',
    'Ancora nessun Dot da mettere in un gruppo.': 'No Dots to put in a group yet.',
    'nome, per esempio lettore-3': 'name, for example reader-3',
    'chi è, cosa fa': 'who it is, what it does',
    'generico': 'generic',
    'ricercatore': 'researcher',
    'custode': 'keeper',
    'apm': 'project manager',
    'ar': 'resources',
    'architetto': 'architect',
    'legale': 'legal',
    'su chiamata': 'on call',
    'nessun capo: sta sotto Nova': 'no boss: it reports to Nova',
    'Fai nascere': 'Bring to life',
    'nome del gruppo': 'group name',
    'Fai il gruppo': 'Make the group',
    'Il file non c’è più: un Dot l’ha tolto di lì.': 'The file is gone: a Dot moved or deleted it.',
    'letto': 'read',
    'scritto': 'written',
    'tolto': 'removed',
    'in coda': 'queued',
    'lavora': 'working',
    'aspetta i suoi': 'waiting for its team',
    'ha compiti in coda': 'has queued tasks',
    'libero': 'free',
    'decide i permessi': 'decides permissions',
    'in corso': 'in progress',
    'in attesa': 'waiting',
    'fatto': 'done',
    'fallito': 'failed',
    'fermato': 'stopped',
    'capo': 'boss',
    'capo di': 'boss of',
    'compito': 'task',
    'Compito': 'Task',
    'Compiti': 'Tasks',
    'Ferma il compito': 'Stop the task',
    'Il custode dei permessi non prende compiti e non legge la posta: decide cosa possono fare gli altri Dot.': 'The permissions keeper takes no tasks and reads no mail: it decides what the other Dots may do.',
    "L'APM non prende compiti e non legge la posta: guida i progetti che Nova gli passa.": 'The APM takes no tasks and reads no mail: it leads the projects Nova hands it.',
    'AR non prende compiti e non legge la posta: sceglie chi lavora ai progetti, e con che cervello.': 'AR takes no tasks and reads no mail: it chooses who works on the projects, and with which brain.',
    "L'Architetto non prende compiti e non legge la posta: fa il piano di sviluppo dei progetti.": 'The Architect takes no tasks and reads no mail: it draws up the projects’ development plan.',
    "Il legale non prende compiti e non legge la posta: risponde quando lo chiamano l'APM o un Dot.": 'Legal takes no tasks and reads no mail: it answers when the APM or a Dot calls it.',
    'Scrivi a': 'Write to',
    'Scrivi al gruppo': 'Write to the group',
    'Un messaggio lo legge al prossimo compito. Un compito va in coda e lo fa da solo.': 'A message is read at the next task. A task is queued and done on its own.',
    'Manda come messaggio': 'Send as a message',
    'Aspetta la tua risposta a una sua domanda: scrivila qui e mandala come messaggio.': 'Waiting for your answer to one of its questions: write it here and send it as a message.',
    'Era la risposta che aspettava: il compito continua.': 'It was the answer it was waiting for: the task goes on.',
    'Affida come compito': 'Hand over as a task',
    'nel gruppo': 'in the group',
    'Nova e tu': 'Nova and you',
    'Nova e te': 'Nova and you',
    'da leggere al prossimo compito': 'to be read at the next task',
    'Ancora niente: affidagli un compito, o scrivigli.': 'Nothing yet: hand it a task, or write to it.',
    'comincia': 'starts',
    'turno': 'turn',
    'nessuno strumento': 'no tools',
    'aspetta': 'waits for',
    'finisce': 'ends',
    'piano': 'plan',
    'passi': 'steps',
    'sale': 'climbs',
    'rapporto': 'report',
    'vault': 'vault',
    'da Nova e te': 'from Nova and you',
    'affidato da': 'handed over by',
    'il rapporto, nell’editor': 'the report, in the editor',
    'Nessun compito.': 'No tasks.',
    'Messaggi qui:': 'Messages here:',
    'i più recenti.': 'the most recent.',
    'Un messaggio al gruppo va nella posta di ogni membro, che lo legge al prossimo compito.': 'A message to the group goes to every member’s mail, who reads it at the next task.',
    'Ancora nessun messaggio.': 'No messages yet.',
    'Lo leggono tutti i membri, al prossimo compito.': 'Every member reads it, at the next task.',
    'Manda al gruppo': 'Send to the group',
    'Affidato a': 'Handed over to',
    'messaggi da leggere': 'messages to read',
    /* --- harness: le chat dei Dot (D392) --- */
    'Quando due Dot si scrivono, la loro chat compare qui.': 'When two Dots write to each other, their chat shows up here.',
    'Lo leggono tutti, al prossimo compito.': 'Everyone reads it, at the next task.',
    'Manda a tutti': 'Send to everyone',
    'Con te': 'With you',
    'Gruppo': 'Group',
    'Con uno, la sua chat; con più di uno, una chat a più voci: scrivi a tutti, e lo leggono al prossimo compito.': 'With one, its chat; with more than one, a chat with several voices: you write to all of them, and they read it at the next task.',
    'Si scrivono fra loro. Quello che scrivi tu va a tutti, e lo leggono al prossimo compito.': 'They write to each other. What you write goes to all of them, and they read it at the next task.',
    'Apri la chat': 'Open the chat',
    'Fra di loro': 'Among themselves',
    'ancora niente': 'nothing yet',
    'Cerca nelle chat…': 'Search the chats…',
    /* --- harness: la cartella dal vivo e i pezzi coperti (D418) --- */
    'Progetti': 'Projects',
    'Nessun progetto.': 'No projects.',
    'Apri la cartella': 'Open the folder',
    'si prepara': 'getting ready',
    'aspetta il via': 'waiting for the go-ahead',
    'fermo': 'stopped',
    'finito': 'finished',
    'Pezzi coperti dal guardiano': 'Pieces covered by the guardian',
    'Sono usciti coperti verso un giudice fuori dal PC. Se non sono segreti, da adesso il giudice li vede.': 'They went out covered to a judge outside the PC. If they are not secrets, from now on the judge sees them.',
    'volta': 'time',
    'volte': 'times',
    'È un segreto': 'It is a secret',
    'Non è un segreto': 'It is not a secret',
    'nuovo': 'new',
    'cambiato': 'changed',
    'qualcosa dentro è cambiato': 'something inside changed',
    'ci lavora adesso': 'working on it now',
    'Segui: apre da solo l’ultimo file scritto': 'Follow: opens the last written file by itself',
    'Segui: si apre da solo l’ultimo file scritto.': 'Follow: the last written file opens by itself.',
    'Segui spento.': 'Follow off.',
    /* --- harness: le domande dei Dot (D419) --- */
    'chiede a': 'asks',
    'il capo chiede': 'the boss asks',
    'alla chat': 'to the chat',
    'domande finite': 'no more questions',
    'voto': 'mark',
    'pezzi coperti': 'covered pieces',
    /* --- harness: le conversazioni fra i Dot e la scheda video (D421, D423) --- */
    'risposta ai colleghi': 'answer to colleagues',
    'risponde a': 'answers',
    'si aspettavano a vicenda con': 'they were waiting for each other with',
    'risponde NOVA': 'NOVA answers',
    'messaggi letti': 'messages read',
    'aspetta la scheda video': 'waits for the graphics card',
    'scheda video': 'graphics card',
    'libera': 'free',
    'ancora occupata': 'still busy',
    'da riguardare': 'to check again',
    /* --- harness: le domande all'utente (D427) --- */
    'chiede a te': 'asks you',
    'hai risposto': 'you answered',
    'non hai risposto in tempo': 'you did not answer in time',
  },
};

/* Le lingue in cui NOVA sa rispondere. `interfaccia` dice se esiste anche il
 * dizionario qui sopra: dove manca, NOVA parla la tua lingua ma i menu
 * restano in italiano - ed e' meglio dirlo nella tendina che lasciarlo
 * scoprire dopo aver cambiato. L'elenco rispecchia nova/lingue.py.
 */
export const OFFERTE = [
  { codice: 'it', nome: 'Italiano' },
  { codice: 'en', nome: 'English' },
  { codice: 'es', nome: 'Espanol' },
  { codice: 'fr', nome: 'Francais' },
  { codice: 'de', nome: 'Deutsch' },
  { codice: 'pt', nome: 'Portugues' },
  { codice: 'nl', nome: 'Nederlands' },
  { codice: 'pl', nome: 'Polski' },
  { codice: 'ru', nome: 'Russkij' },
  { codice: 'zh', nome: 'Zhongwen' },
  { codice: 'ja', nome: 'Nihongo' },
].map(l => ({ ...l, interfaccia: l.codice === 'it' || LINGUE[l.codice] !== undefined }));

let corrente = 'it';

/** Il testo nella lingua scelta. Se manca, resta l'italiano. */
export function T(testo) {
  if (corrente === 'it') return testo;
  const d = LINGUE[corrente];
  if (!d) return testo;
  const chiave = String(testo);
  if (d[chiave] !== undefined) return d[chiave];
  // Le stringhe scritte nell'HTML arrivano con gli a capo e i rientri del
  // sorgente: si confronta anche la versione a spazi normalizzati, altrimenti
  // ogni frase su piu' righe risulterebbe non tradotta.
  const piatto = chiave.replace(/\s+/g, ' ').trim();
  return d[piatto] !== undefined ? d[piatto] : testo;
}

export function linguaCorrente() { return corrente; }

/** Chiede al guscio quale lingua e' configurata. Non si aspetta all'infinito. */
export async function avviaLingua(invoke) {
  if (!invoke) return corrente;
  try {
    const cfg = await Promise.race([
      invoke('config_leggi'),
      new Promise(r => setTimeout(() => r(null), 400)),
    ]);
    const l = cfg?.ui?.lingua;
    if (l && (l === 'it' || LINGUE[l])) corrente = l;
  } catch (_) { /* il guscio non c'e': si resta in italiano */ }
  return corrente;
}

export function impostaLingua(codice) {
  corrente = (codice === 'it' || LINGUE[codice]) ? codice : 'it';
  return corrente;
}

/* Attributi che l'utente legge. `value` no: e' un dato, non un'etichetta. */
const ATTRIBUTI = ['title', 'placeholder', 'aria-label'];

/**
 * Traduce il documento gia' scritto nell'HTML.
 *
 * Solo quello: il testo che arriva dopo - le battute della conversazione, le
 * risposte di NOVA, quello che scrive l'utente - non passa mai di qui. Un
 * traduttore che gira su tutto il DOM prima o poi riscrive una frase
 * dell'utente, e sarebbe un danno peggiore di un'etichetta in italiano.
 */
export function traduciDocumento(radice = document) {
  if (corrente === 'it') return;
  const camminatore = document.createTreeWalker(radice, NodeFilter.SHOW_TEXT, {
    acceptNode(n) {
      const p = n.parentElement;
      if (!p) return NodeFilter.FILTER_REJECT;
      const tag = p.tagName;
      if (tag === 'SCRIPT' || tag === 'STYLE') return NodeFilter.FILTER_REJECT;
      return n.nodeValue.trim() ? NodeFilter.FILTER_ACCEPT : NodeFilter.FILTER_REJECT;
    },
  });
  const nodi = [];
  while (camminatore.nextNode()) nodi.push(camminatore.currentNode);
  for (const n of nodi) {
    const grezzo = n.nodeValue;
    const tradotto = T(grezzo.trim());
    if (tradotto !== grezzo.trim()) {
      // si conservano gli spazi attorno: tolti, le frasi si incollano
      const pre = grezzo.match(/^\s*/)[0];
      const post = grezzo.match(/\s*$/)[0];
      n.nodeValue = pre + tradotto + post;
    }
  }
  for (const el of radice.querySelectorAll('[title],[placeholder],[aria-label]')) {
    for (const a of ATTRIBUTI) {
      const v = el.getAttribute(a);
      if (v) {
        const t = T(v);
        if (t !== v) el.setAttribute(a, t);
      }
    }
  }
  const titolo = document.querySelector('title');
  if (titolo) document.title = T(titolo.textContent);
}
