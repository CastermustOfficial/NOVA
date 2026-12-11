# -*- coding: utf-8 -*-
"""Il demone fa un turno con un cervello che e' un **programma**, non un URL.

Meta' della scala di NOVA non sta dietro a un indirizzo: `claude`, `gemini`,
`glm` e chiunque altro sia dichiarato in `brains.cli` sono binari che si
lanciano, ricevono un prompt e stampano una risposta (D219). Finora il turno
del demone sapeva parlare solo in HTTP, e a un gradino di quella meta'
rispondeva «non so ancora farlo» — cioe' su una macchina la cui scala
comincia con una CLI il turno in Rust non partiva **mai**, e ogni messaggio
ripiegava sul Python.

Questa prova accende il demone vero con una scala che comincia con una CLI
finta, e guarda le quattro cose che non si vedono da fuori:

1. `agente/pronto` dice **si'**, ed e' quello che decide la strada prima di
   imboccarla: un ripiego dopo aver gia' eseguito degli strumenti li
   eseguirebbe due volte;
2. il prompt che la CLI riceve e' quello intero — istruzioni di sistema,
   domanda dell'utente, scambi di prima — perche' una CLI non ha sessione e
   la continuita' gliela da' NOVA;
3. il `{model}` della configurazione finisce davvero sulla riga di comando;
4. una CLI che nel PATH non c'e' lo dice **prima** di lanciarla, e lo dice
   nel modo giusto: «riavvia NOVA» prima di «installalo» (D193).

Esce 2 — «qui non si puo' provare» — se il demone non e' costruito.
"""
import json
import os
import subprocess
import sys
import tempfile
import time
from pathlib import Path

RADICE = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(RADICE))
sys.stdout.reconfigure(encoding="utf-8", errors="replace")

NOME = "novad.exe" if os.name == "nt" else "novad"
DEMONE = next((p for p in (RADICE / "core" / "target" / "release" / NOME,
                           RADICE / "core" / "target" / "debug" / NOME)
               if p.is_file()), None)
if DEMONE is None:
    print("Il demone non e' costruito per questo sistema. Per averlo:")
    print("  cd core && cargo build --release --bin novad")
    sys.exit(2)

passati = 0
falliti: list[str] = []


def controlla(nome, condizione, dettaglio=""):
    global passati
    if condizione:
        passati += 1
        print(f"  [ok ] {nome}")
    else:
        falliti.append(nome)
        print(f"  [NO ] {nome}  {dettaglio}")


from nova.core_client import CoreClient, CoreError               # noqa: E402


def turno(c, **cosa) -> str:
    """Il turno, o il guasto: qui contano tutti e due.

    Un cervello che non parte non e' una risposta triste, e' un errore del
    metodo — come un indirizzo irraggiungibile. Quello che si guarda e'
    **cosa dice**, e quindi qui torna in tutti e due i casi il testo che
    arriverebbe sotto gli occhi dell'utente.
    """
    try:
        return json.dumps(c.request("agente/turno", cosa), ensure_ascii=False)
    except CoreError as e:
        return str(e)

casa = tempfile.mkdtemp(prefix="nova-cli-")
(Path(casa) / "NOVA").mkdir(parents=True, exist_ok=True)

# ------------------------------------------------------- la CLI finta
#
# E' uno script Python lanciato con l'interprete che sta gia' girando, e il
# motivo e' che deve funzionare identica su Windows e altrove: un `.sh` col
# shebang non parte su Windows, un `.cmd` non parte altrove, e una prova che
# gira solo su meta' delle macchine non prova la meta' che conta.
#
# Scrive su un file quello che ha ricevuto: il prompt su stdin e la riga di
# comando. Sono le due cose che da fuori non si vedono e che, sbagliate, non
# danno un errore — danno una CLI che risponde peggio senza saper dire perche'.
TRACCIA = Path(casa) / "ricevuto.jsonl"
FINTA = Path(casa) / "finta_cli.py"
# I modelli che la CLI finta dice di avere, quando il file c'e' (D461): con
# `models` li elenca, e un `--model` che non e' fra quelli lo rifiuta.
ELENCO = Path(casa) / "elenco_modelli.txt"
FINTA.write_text(
    "import json, os, sys\n"
    "elenco = r'" + str(ELENCO) + "'\n"
    "modelli = open(elenco, encoding='utf-8').read().split() if os.path.isfile(elenco) else None\n"
    "def traccia(prompt):\n"
    "    with open(r'" + str(TRACCIA) + "', 'a', encoding='utf-8') as f:\n"
    "        f.write(json.dumps({'argv': sys.argv[1:], 'prompt': prompt},\n"
    "                           ensure_ascii=False) + '\\n')\n"
    "if sys.argv[1:2] == ['models']:\n"
    "    traccia('')\n"
    "    print('Fetching available models...')\n"
    "    print('\\n'.join(m + '\\tModello finto' for m in (modelli or [])))\n"
    "    raise SystemExit(0)\n"
    "if '--flusso' in sys.argv:\n"
    "    # Resta accesa (D462): una riga di JSON per domanda, un evento per\n"
    "    # la fine del turno. Di ogni domanda scrive chi e' (il suo pid).\n"
    "    sys.stdout.write(json.dumps({'event': 'init', 'init': {}}) + '\\n'); sys.stdout.flush()\n"
    "    for riga in sys.stdin.buffer:\n"
    "        domanda = json.loads(riga.decode('utf-8'))['message']['content']\n"
    "        with open(r'" + str(TRACCIA) + "', 'a', encoding='utf-8') as f:\n"
    "            f.write(json.dumps({'argv': sys.argv[1:], 'prompt': domanda, 'pid': os.getpid()},\n"
    "                               ensure_ascii=False) + '\\n')\n"
    "        if domanda.rstrip().endswith('fai un errore'):\n"
    "            esito = {'status': 'ERROR', 'response': '', 'error': 'manca la chiave'}\n"
    "        else:\n"
    "            esito = {'status': 'SUCCESS', 'response': 'Ho risposto io, la CLI accesa.'}\n"
    "        sys.stdout.write(json.dumps({'event': 'step_update', 'step_update':\n"
    "            {'step_type': 'agent_response', 'text_delta': 'Ho'}}) + '\\n')\n"
    "        sys.stdout.write(json.dumps({'event': 'result', 'result': esito}) + '\\n'); sys.stdout.flush()\n"
    "    raise SystemExit(0)\n"
    "traccia(sys.stdin.buffer.read().decode('utf-8'))\n"
    "if '--fai-finta-di-morire' in sys.argv:\n"
    "    sys.stderr.write('manca la chiave')\n"
    "    raise SystemExit(1)\n"
    "if modelli is not None and '--model' in sys.argv:\n"
    "    chiesto = sys.argv[sys.argv.index('--model') + 1]\n"
    "    if chiesto not in modelli:\n"
    "        sys.stderr.write('error: invalid model selection: ' + chiesto)\n"
    "        raise SystemExit(1)\n"
    "print('Ho risposto io, la CLI.')\n",
    encoding="utf-8")


def ricevuti() -> list[dict]:
    if not TRACCIA.is_file():
        return []
    return [json.loads(r) for r in TRACCIA.read_text(encoding="utf-8").splitlines() if r]


def configura(spec: dict, brain: str = "finta", modello: str = "modello-di-prova") -> None:
    (Path(casa) / "NOVA" / "config.json").write_text(json.dumps({
        "system_prompt": "Sei NOVA di prova. Utente: {user}.",
        # Una porta chiusa apposta: se il turno ripiegasse sull'HTTP invece
        # di lanciare il programma, questa prova lo vedrebbe come un guasto
        # di rete invece di passare per sbaglio.
        "server": {"host": "127.0.0.1", "port": 1},
        "model": {"max_tool_iterations": 4},
        "kb": {"vault_path": str(Path(casa) / "vault"), "procedure": False, "auto_seed": False},
        "brains": {
            "active": brain,
            "cli": {"finta": spec},
            "routing": {
                "scala": ["primo"],
                "tiers": {"primo": {"brain": brain, "model": modello}},
                "escalation_automatica": False,
            },
        },
    }, ensure_ascii=False), encoding="utf-8")
    # Come lo scrive il pannello, con la copia buona accanto (D410): se no,
    # con un Dot al lavoro, il demone lo prenderebbe per la mano del Dot e
    # lo rimetterebbe com'era. Il demone riguarda dopo 300 ms, e la copia
    # scritta subito dopo il file arriva in tempo.
    _scritto = (Path(casa) / "NOVA" / "config.json")
    (_scritto.parent / "copie-buone").mkdir(parents=True, exist_ok=True)
    (_scritto.parent / "copie-buone" / "config.json").write_bytes(_scritto.read_bytes())


configura({"binary": sys.executable,
           "args": [str(FINTA), "--model", "{model}"],
           "etichetta": "Finta", "timeout": 60})

endpoint = (rf"\\.\pipe\nova-cli-{os.getpid()}" if os.name == "nt"
            else str(Path(casa) / "nova.sock"))
ambiente = dict(os.environ)
ambiente["APPDATA"] = casa
ambiente["HOME"] = casa
ambiente["USERPROFILE"] = casa
ambiente["XDG_CONFIG_HOME"] = casa
ambiente["XDG_RUNTIME_DIR"] = casa
# Una CLI accesa e ferma si spegne dopo venti secondi, non dopo dieci minuti
# (D462): abbastanza perche' due domande di fila la trovino, anche a macchina
# occupata, e poco abbastanza da aspettarlo in una prova.
ambiente["NOVA_CLI_ACCESA_S"] = "20"

processo = subprocess.Popen(
    [str(DEMONE), "--endpoint", endpoint, "--log", "warn"],
    env=ambiente, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE)

try:
    scadenza = time.time() + 20
    while time.time() < scadenza and processo.poll() is None:
        if CoreClient.disponibile(endpoint):
            break
        time.sleep(0.3)
    else:
        fine = (processo.stderr.read() or b"").decode("utf-8", "replace")[-400:]
        print(f"  il demone non ha risposto su {endpoint}: {fine}")
        processo.kill()
        sys.exit(2)

    print("\n1. con una CLI in cima, il turno in Rust si dichiara pronto")
    with CoreClient(endpoint, timeout=90) as c:
        p = c.request("agente/pronto", {})
    controlla("pronto", p.get("pronto") is True,
              json.dumps(p, ensure_ascii=False)[:200])
    controlla("e il gradino e' quello dichiarato", p.get("gradini") == ["primo"],
              str(p.get("gradini")))

    print("\n2. il turno lancia il programma e la sua uscita e' la risposta")
    with CoreClient(endpoint, timeout=90) as c:
        r = c.request("agente/turno", {"testo": "dimmi che ore sono"})
    controlla("il turno finisce con una risposta", r.get("esito") == "risposto",
              json.dumps(r, ensure_ascii=False)[:200])
    controlla("e la risposta e' quella che ha stampato la CLI",
              "Ho risposto io, la CLI." in (r.get("risposta") or ""),
              str(r.get("risposta"))[:150])
    controlla("la CLI e' stata lanciata una volta sola", len(ricevuti()) == 1,
              str(len(ricevuti())))

    print("\n3. il prompt che riceve e' quello intero: non ha sessione")
    primo = ricevuti()[0]
    controlla("ci sono le istruzioni di sistema",
              primo["prompt"].startswith("Sei NOVA di prova."),
              primo["prompt"][:120])
    controlla("con i segnaposto gia' sostituiti", "{user}" not in primo["prompt"],
              primo["prompt"][:120])
    controlla("e la domanda dell'utente, marcata come sua",
              "UTENTE: dimmi che ore sono" in primo["prompt"],
              primo["prompt"][-200:])

    print("\n4. il modello della configurazione arriva sulla riga di comando")
    controlla("il segnaposto e' stato sostituito",
              primo["argv"][-2:] == ["--model", "modello-di-prova"],
              str(primo["argv"]))
    controlla("e non e' rimasto {model} da nessuna parte",
              not any("{model}" in a for a in primo["argv"]), str(primo["argv"]))

    print("\n5. la conversazione resta, ed e' NOVA a ridargliela")
    with CoreClient(endpoint, timeout=90) as c:
        c.request("agente/turno", {"testo": "e invece adesso che giorno e'"})
    secondo = ricevuti()[1]
    controlla("nel secondo prompt c'e' anche il primo giro",
              "UTENTE: dimmi che ore sono" in secondo["prompt"],
              secondo["prompt"][-300:])
    controlla("e cosa aveva risposto la CLI, marcato come suo",
              "ASSISTENTE: Ho risposto io, la CLI." in secondo["prompt"],
              secondo["prompt"][-300:])

    print("\n6. un programma che non c'e' lo dice prima di lanciarlo")
    configura({"binary": "non-esiste-questo-programma-qui"})
    with CoreClient(endpoint, timeout=90) as c:
        p = c.request("agente/pronto", {})
        detto = turno(c, testo="ci provi lo stesso?", sessione="altra")
    controlla("non pronto", p.get("pronto") is False, json.dumps(p)[:200])
    # «Installalo» da solo manderebbe a reinstallare una cosa che c'e' gia':
    # un processo eredita il PATH da quando e' partito, e una CLI installata
    # mentre NOVA gira resta invisibile finche' NOVA non riparte (D193).
    controlla("e il motivo dice prima di riavviare, poi di installare",
              "riavvia NOVA" in (p.get("perche") or ""), str(p.get("perche")))
    controlla("il turno non finge di aver risposto",
              "non-esiste-questo-programma-qui" in detto, detto[:250])
    controlla("e dice anche da dove si toglie", "brains.cli" in detto, detto[:250])

    print("\n7. una CLI che non stampa niente e' un guasto, non una risposta vuota")
    configura({"binary": sys.executable,
               "args": [str(FINTA), "--fai-finta-di-morire"],
               "etichetta": "Finta"})
    with CoreClient(endpoint, timeout=90) as c:
        detto = turno(c, testo="e qui cosa succede", sessione="terza")
    controlla("il guasto arriva fino all'utente", "Finta" in detto, detto[:250])
    controlla("con dentro quel che la CLI ha scritto su stderr",
              "manca la chiave" in detto,
              "buttare stderr lascerebbe un errore che non dice niente: "
              + detto[:250])

    print("\n8. un modello sparito dall'elenco della CLI si scopre, e il turno riprova (D461)")
    # Il primo dicembre Antigravity ha tolto i modelli Flash: il catalogo,
    # che si rifa' una volta al giorno, aveva ancora quello vecchio, e ogni
    # turno falliva in due secondi.
    CATALOGO = Path(casa) / "NOVA" / "modelli.json"

    def catalogo(modelli):
        CATALOGO.write_text(json.dumps({"quando": int(time.time()),
                                        "elenchi": {sys.executable: modelli}}), encoding="utf-8")

    def con_elenco(modello):
        configura({"binary": sys.executable, "args": [str(FINTA), "--model", "{model}"],
                   "elenco_modelli": [str(FINTA), "models"], "etichetta": "Finta", "timeout": 60},
                  modello=modello)

    def lanci_da(quanti_prima):
        return [x["argv"] for x in ricevuti()[quanti_prima:]]

    catalogo(["finto-1-rapido"])
    ELENCO.write_text("finto-2-rapido\nfinto-2-lento\n", encoding="utf-8")
    con_elenco("ultimo:finto-*-rapido")
    prima = len(ricevuti())
    with CoreClient(endpoint, timeout=90) as c:
        detto = turno(c, testo="ci sei ancora?", sessione="quarta")
    controlla("il turno risponde lo stesso", "Ho risposto io, la CLI." in detto, detto[:300])
    controlla("ha provato col modello del catalogo, riletto l'elenco, e riprovato con quello di adesso",
              lanci_da(prima) == [["--model", "finto-1-rapido"], ["models"], ["--model", "finto-2-rapido"]],
              str(lanci_da(prima)))
    controlla("e il catalogo adesso ha l'elenco nuovo",
              json.loads(CATALOGO.read_text(encoding="utf-8"))["elenchi"][sys.executable]
              == ["finto-2-rapido", "finto-2-lento"], CATALOGO.read_text(encoding="utf-8")[:200])
    prima = len(ricevuti())
    with CoreClient(endpoint, timeout=90) as c:
        detto = turno(c, testo="e adesso?", sessione="quarta")
    controlla("il turno dopo parte subito col modello giusto",
              "Ho risposto io, la CLI." in detto and lanci_da(prima) == [["--model", "finto-2-rapido"]],
              str(lanci_da(prima)))
    # Se di quella forma non ce n'e' piu' nessuno, sceglie la CLI.
    catalogo(["finto-2-rapido"])
    ELENCO.write_text("finto-3-lento\n", encoding="utf-8")
    prima = len(ricevuti())
    with CoreClient(endpoint, timeout=90) as c:
        detto = turno(c, testo="e senza nessun rapido?", sessione="quinta")
    controlla("senza piu' un modello di quella forma, la CLI parte senza modello",
              "Ho risposto io, la CLI." in detto
              and lanci_da(prima) == [["--model", "finto-2-rapido"], ["models"], []], str(lanci_da(prima)))
    # Un modello che c'e' ancora: il guasto e' un altro, e non si riprova.
    catalogo(["finto-3-lento"])
    configura({"binary": sys.executable,
               "args": [str(FINTA), "--fai-finta-di-morire", "--model", "{model}"],
               "elenco_modelli": [str(FINTA), "models"], "etichetta": "Finta", "timeout": 60},
              modello="ultimo:finto-*-lento")
    prima = len(ricevuti())
    with CoreClient(endpoint, timeout=90) as c:
        detto = turno(c, testo="e se muori?", sessione="sesta")
    controlla("un guasto col modello che c'e' ancora resta un guasto, senza un secondo giro",
              "manca la chiave" in detto
              and lanci_da(prima) == [["--fai-finta-di-morire", "--model", "finto-3-lento"], ["models"]],
              detto[:200] + " " + str(lanci_da(prima)))
    # Un nome scritto dall'utente e' una sua scelta: non lo si cambia.
    con_elenco("finto-1-rapido")
    prima = len(ricevuti())
    with CoreClient(endpoint, timeout=90) as c:
        detto = turno(c, testo="e col nome scritto a mano?", sessione="settima")
    controlla("un modello scritto per nome non si sostituisce: l'errore arriva com'e'",
              "invalid model selection: finto-1-rapido" in detto
              and lanci_da(prima) == [["--model", "finto-1-rapido"]],
              detto[:200] + " " + str(lanci_da(prima)))

    print("\n9. una CLI che sa restare accesa non riparte a ogni domanda (D462)")
    # L'11 dicembre Antigravity, lanciata per ogni domanda, ci metteva da sei
    # a sette secondi a dire «ok»; accesa, poco piu' di quattro, e la
    # conversazione la tiene lei.

    def vivo(pid: int) -> bool:
        if os.name == "nt":
            import ctypes
            maniglia = ctypes.windll.kernel32.OpenProcess(0x1000, False, pid)
            if not maniglia:
                return False
            codice = ctypes.c_ulong()
            ctypes.windll.kernel32.GetExitCodeProcess(maniglia, ctypes.byref(codice))
            ctypes.windll.kernel32.CloseHandle(maniglia)
            return codice.value == 259
        try:
            os.kill(pid, 0)
        except OSError:
            return False
        # Un processo finito che nessuno ha ancora raccolto non e' vivo.
        try:
            return Path(f"/proc/{pid}/stat").read_text().split(") ")[-1][0] != "Z"
        except OSError:
            return True

    def aspetta_che(cosa, secondi=60):
        fine = time.time() + secondi
        while time.time() < fine:
            if cosa():
                return True
            time.sleep(0.3)
        return cosa()

    def accesa(modello="modello-di-prova", spenta=False):
        spec = {"binary": sys.executable, "args": [str(FINTA), "--model", "{model}"],
                "accesa": [str(FINTA), "--flusso", "--model", "{model}"],
                "etichetta": "Finta", "timeout": 60}
        if spenta:
            spec["accesa"] = []
        configura(spec, modello=modello)

    def chiedi(testo, **altro):
        prima = len(ricevuti())
        with CoreClient(endpoint, timeout=90) as c:
            detto = turno(c, testo=testo, sessione="accesa", **altro)
        return detto, ricevuti()[prima:]

    ELENCO.unlink()
    accesa()
    detto, uno = chiedi("prima domanda")
    controlla("la prima domanda la accende, e lei risponde",
              "Ho risposto io, la CLI accesa." in detto and len(uno) == 1
              and uno[0]["argv"] == ["--flusso", "--model", "modello-di-prova"], detto[:200] + str(uno)[:200])
    controlla("appena accesa riceve tutto: le istruzioni e la domanda",
              uno[0]["prompt"].startswith("Sei NOVA di prova.") and "UTENTE: prima domanda" in uno[0]["prompt"],
              uno[0]["prompt"][:200])
    detto, due = chiedi("seconda domanda")
    controlla("la seconda domanda va allo stesso programma, che non e' ripartito",
              "Ho risposto io, la CLI accesa." in detto and len(due) == 1 and due[0]["pid"] == uno[0]["pid"],
              str(due)[:200])
    controlla("e riceve la domanda e basta: il resto lo sa gia'",
              due[0]["prompt"].startswith("seconda domanda") and "Sei NOVA di prova." not in due[0]["prompt"]
              and "prima domanda" not in due[0]["prompt"], due[0]["prompt"][:200])
    # Un altro modello nel pannello: quella accesa non va piu' bene.
    accesa(modello="altro-modello")
    detto, tre = chiedi("terza domanda")
    controlla("cambiato il modello se ne accende un'altra, e quella di prima si spegne",
              len(tre) == 1 and tre[0]["pid"] != uno[0]["pid"]
              and tre[0]["argv"] == ["--flusso", "--model", "altro-modello"]
              and aspetta_che(lambda: not vivo(uno[0]["pid"]), 20), str(tre)[:200])
    controlla("e quella nuova riceve tutta la conversazione, non solo l'ultima domanda",
              tre[0]["prompt"].startswith("Sei NOVA di prova.") and "UTENTE: prima domanda" in tre[0]["prompt"]
              and "UTENTE: terza domanda" in tre[0]["prompt"], tre[0]["prompt"][:300])
    # Ricominciare da capo vale anche per lei.
    detto, quattro = chiedi("quarta domanda", nuova=True)
    controlla("una conversazione ricominciata ne accende una nuova, che non sa niente di prima",
              len(quattro) == 1 and quattro[0]["pid"] != tre[0]["pid"]
              and "terza domanda" not in quattro[0]["prompt"] and "UTENTE: quarta domanda" in quattro[0]["prompt"],
              str(quattro)[:300])
    # Un errore del turno arriva all'utente, e quella CLI non si riusa.
    detto, cinque = chiedi("adesso fai un errore")
    controlla("un errore del turno arriva com'e'",
              "Finta" in detto and "manca la chiave" in detto and cinque[0]["pid"] == quattro[0]["pid"],
              detto[:200])
    detto, sei = chiedi("e dopo l'errore?")
    controlla("dopo un errore se ne accende un'altra, con tutta la conversazione",
              "Ho risposto io, la CLI accesa." in detto and sei[0]["pid"] != quattro[0]["pid"]
              and sei[0]["prompt"].startswith("Sei NOVA di prova.") and "UTENTE: e dopo l'errore?" in sei[0]["prompt"],
              str(sei)[:300])
    # Se qualcuno la chiude da fuori, la domanda dopo non se ne accorge.
    if os.name == "nt":
        subprocess.run(["taskkill", "/F", "/PID", str(sei[0]["pid"])], capture_output=True)
    else:
        os.kill(sei[0]["pid"], 9)
    aspetta_che(lambda: not vivo(sei[0]["pid"]), 20)
    detto, sette = chiedi("ci sei ancora?")
    controlla("chiusa da fuori, la domanda dopo ne accende un'altra e ha la sua risposta",
              "Ho risposto io, la CLI accesa." in detto and len(sette) == 1 and sette[0]["pid"] != sei[0]["pid"],
              detto[:200] + str(sette)[:200])
    # Ferma da troppo, si spegne da sola: non aspetta la domanda dopo.
    controlla("lasciata ferma si spegne da sola (qui dopo venti secondi)",
              vivo(sette[0]["pid"]) and aspetta_che(lambda: not vivo(sette[0]["pid"]), 90))
    detto, otto = chiedi("e dopo che ti sei spenta?")
    controlla("e la domanda dopo la riaccende",
              "Ho risposto io, la CLI accesa." in detto and otto[0]["pid"] != sette[0]["pid"]
              and otto[0]["prompt"].startswith("Sei NOVA di prova."), str(otto)[:200])
    # Chi non la vuole accesa lo scrive, e torna un lancio per domanda.
    accesa(spenta=True)
    detto, nove = chiedi("e senza restare accesa?")
    controlla("con «accesa» vuoto si lancia una volta per domanda, come prima",
              "Ho risposto io, la CLI." in detto and len(nove) == 1 and "pid" not in nove[0]
              and nove[0]["argv"] == ["--model", "modello-di-prova"]
              and aspetta_che(lambda: not vivo(otto[0]["pid"]), 20), detto[:200] + str(nove)[:200])

finally:
    processo.terminate()
    try:
        processo.wait(timeout=10)
    except subprocess.TimeoutExpired:
        processo.kill()

print(f"\n{passati} controlli passati, {len(falliti)} falliti")
if falliti:
    print("::error::test_demone_cli: " + "; ".join(falliti))
    sys.exit(1)
sys.exit(0)
