# -*- coding: utf-8 -*-
"""Il microfono del risveglio: cambia senza riavviare (D464), e se manca si
aspetta (D465).

Il 21 dicembre Gio ha scelto dal pannello il microfono di una cassa. Il
pannello lo mostrava come scelto, e NOVA ha continuato ad ascoltare dalle
cuffie di prima: il ciclo del risveglio il microfono lo leggeva una volta,
quando partiva.

Qui il demone parte col risveglio acceso e un microfono che non c'e'; poi la
configurazione cambia, come quando la scrive il pannello, e si guarda nel
registro da quale microfono prova ad ascoltare. Il nome di un microfono che
non c'e' finisce nel registro a ogni giro («non trovato, uso il
predefinito»), e basta quello: non serve una scheda audio, e su Windows e
Mac, dove il microfono e' quello vero, un giro dura un ascolto a vuoto.

Il 22 dicembre le cuffie si sono scollegate per dieci secondi: cinque «nessun
microfono disponibile» di fila, e il ciclo si e' spento per sempre. La terza
parte lo rifa' su Linux, dove a ALSA si puo' dare un microfono che legge da
un file: finche' il file non c'e' non si apre. Passano piu' di cinque
tentativi, poi il file nasce, e il ciclo lo deve prendere da solo. Altrove
questa parte non si puo' fare e lo si dice.

Il motore di ascolto e' finto: due file vuoti, quanto basta perche' il ciclo
parta. Nessuno lo esegue, a meno che nella stanza qualcuno parli; e allora
non parte, e la registrazione non resta sul disco (la prova e' in
`nova-voce`).

Esce 2 — «qui non si puo' provare» — se il demone non e' costruito.
"""
import json
import os
import subprocess
import sys
import tempfile
import threading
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
    print("  cd core && cargo build --release -p novad")
    sys.exit(2)

from nova.core_client import CoreClient                           # noqa: E402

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


PRIMO = "microfono-di-prova-che-non-c-e-uno"
SECONDO = "microfono-di-prova-che-non-c-e-due"

casa = tempfile.mkdtemp(prefix="nova-microfono-")
cartella_nova = Path(casa) / "NOVA"
cartella_nova.mkdir(parents=True, exist_ok=True)
motore = Path(casa) / "ascolto"
motore.mkdir()
(motore / ("whisper-cli.exe" if os.name == "nt" else "whisper-cli")).write_bytes(b"")
(motore / "ggml-small.bin").write_bytes(b"")


def configura(microfono):
    scritto = cartella_nova / "config.json"
    scritto.write_text(json.dumps({
        "kb": {"enabled": False},
        "voice": {"enabled": True, "wake_enabled": False, "microfono": microfono},
    }, ensure_ascii=False), encoding="utf-8")
    # Come lo scrive il pannello, con la copia buona accanto (D410).
    (scritto.parent / "copie-buone").mkdir(parents=True, exist_ok=True)
    (scritto.parent / "copie-buone" / "config.json").write_bytes(scritto.read_bytes())


configura(PRIMO)
endpoint = (rf"\\.\pipe\nova-microfono-{os.getpid()}" if os.name == "nt"
            else str(Path(casa) / "nova.sock"))
ambiente = dict(os.environ)
ambiente.update({"APPDATA": casa, "HOME": casa, "USERPROFILE": casa,
                 "XDG_CONFIG_HOME": casa, "XDG_RUNTIME_DIR": casa,
                 "NOVA_ASCOLTO": str(motore)})
# Il microfono finto della terza parte: ALSA lo apre solo se il file da cui
# legge esiste, e il file nasce quando il microfono deve «tornare». E' una
# coda, riempita di silenzio a passo d'uomo: da un file vero ALSA leggerebbe
# senza fermarsi mai, e il demone riempirebbe la memoria.
finto = Path(casa) / "microfono.raw"
if sys.platform.startswith("linux"):
    schede = Path(casa) / "schede.conf"
    schede.write_text(f"""pcm.!default {{
    type file
    slave.pcm null
    file /dev/null
    infile {finto}
    format raw
}}
ctl.!default {{ type null }}
""", encoding="utf-8")
    ambiente["ALSA_CONFIG_PATH"] = f"/usr/share/alsa/alsa.conf:{schede}"

registro = Path(casa) / "novad.log"
uscita = open(registro, "wb")
processo = subprocess.Popen([str(DEMONE), "--endpoint", endpoint, "--log", "debug"],
                            env=ambiente, stdout=uscita, stderr=subprocess.STDOUT)


def capacita(nome, **args):
    with CoreClient(endpoint, timeout=30) as c:
        return c.request("capabilities/call", {"name": nome, "args": args})


def quante(parola):
    return registro.read_text(encoding="utf-8", errors="replace").count(parola)


def silenzio_nel_microfono():
    """Zeri nella coda, un decimo di secondo per volta, finche' c'e' chi legge."""
    while processo.poll() is None:
        try:
            with open(finto, "wb", buffering=0) as coda:
                while processo.poll() is None:
                    coda.write(bytes(40_000))
                    time.sleep(0.1)
        except OSError:                                           # chi leggeva ha chiuso
            time.sleep(0.05)


def righe():
    return registro.read_text(encoding="utf-8", errors="replace").splitlines()


def aspetta(condizione, secondi):
    scadenza = time.time() + secondi
    while time.time() < scadenza:
        if condizione():
            return True
        time.sleep(0.2)
    return condizione()


try:
    scadenza = time.time() + 20
    while time.time() < scadenza and processo.poll() is None:
        if CoreClient.disponibile(endpoint):
            break
        time.sleep(0.3)
    else:
        print("  il demone non ha risposto:", registro.read_text(errors="replace")[-400:])
        processo.kill()
        sys.exit(1)

    print("1. il ciclo parte dal microfono scelto")
    r = capacita("voce.risveglio", acceso=True)
    controlla("il risveglio si accende", r.get("acceso") is True and r.get("gia_acceso") is False,
              str(r))
    controlla("e dice da quale microfono", r.get("microfono") == PRIMO, str(r))
    controlla("il primo giro lo cerca", aspetta(lambda: quante(PRIMO) >= 1, 30),
              registro.read_text(errors="replace")[-600:])

    print("\n2. cambiato nel pannello, vale dal giro dopo")
    configura(SECONDO)
    # Con una scheda audio un giro e' un ascolto a vuoto: otto secondi, piu'
    # cinque di pausa se il microfono predefinito e' muto.
    controlla("il ciclo cerca quello nuovo, senza che nessuno lo riavvii",
              aspetta(lambda: quante(SECONDO) >= 1, 45),
              registro.read_text(errors="replace")[-600:])
    del_primo = quante(PRIMO)
    controlla("e da li' in poi solo quello",
              aspetta(lambda: quante(SECONDO) >= 2, 45) and quante(PRIMO) == del_primo,
              f"primo {quante(PRIMO)} (era {del_primo}), secondo {quante(SECONDO)}")
    controlla("il ciclo e' partito una volta sola", quante("risveglio acceso") == 1,
              str(quante("risveglio acceso")))
    controlla("che quello scelto manchi e' un avviso solo, non uno a ogni giro",
              sum(1 for r in righe() if SECONDO in r and "WARN" in r) == 1,
              str([r[-160:] for r in righe() if SECONDO in r][:4]))

    print("\n3. un microfono che manca si aspetta")
    if not sys.platform.startswith("linux"):
        print("  [ -- ] il microfono finto e' di ALSA: questa parte si fa su Linux")
    else:
        # Sette tentativi: col quinto, prima, il ciclo si spegneva.
        controlla("dopo sette tentativi il risveglio e' ancora acceso",
                  aspetta(lambda: quante(SECONDO) >= 7, 40)
                  and capacita("voce.risveglio").get("acceso") is True
                  and quante("risveglio spento") == 0, "\n".join(righe()[-6:]))
        controlla("e che manca lo si dice una volta", quante("aspetto che torni") == 1,
                  str(quante("aspetto che torni")))
        os.mkfifo(finto)
        threading.Thread(target=silenzio_nel_microfono, daemon=True).start()
        # Il microfono finto consegna zero: e' «muto», cioe' c'e' e si apre.
        # Muto si dice alla seconda finestra (D467), una ventina di secondi.
        controlla("tornato il microfono, il ciclo lo riprende da solo",
                  aspetta(lambda: quante("il microfono non consegna niente") >= 1, 70)
                  and capacita("voce.risveglio").get("acceso") is True, "\n".join(righe()[-6:]))
        controlla("sempre lo stesso ciclo", quante("risveglio acceso") == 1,
                  str(quante("risveglio acceso")))
    try:
        capacita("voce.risveglio", acceso=False)
    except Exception:                                             # noqa: BLE001
        pass
finally:
    if processo.poll() is None:
        processo.kill()
        processo.wait(10)
    uscita.close()

print(f"\n{passati} passati, {len(falliti)} falliti")
for f in falliti:
    print(f"  - {f}")
if falliti:
    sys.exit(1)
