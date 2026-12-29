# -*- coding: utf-8 -*-
"""NOVA su un altro dispositivo: il programma del tablet e la sua pagina (D449).

Deciso con Gio il 27 novembre: un tablet che e' «solo NOVA», una specie di
Alexa, col lavoro fatto dal PC. Il programma (`core/tablet`) entra dal
portale e mostra l'orb e la chat con le stesse pagine del guscio.

Si costruisce per Android, con attrezzi che la suite non ha: qui si guarda
il sorgente, come per il pannello. Le regole del canale si provano in
`nova-portale` (`cliente`), quello che uno schermo mostra in `nova-proto`
(`vista`). Qui si guarda che:

1. il programma sta fuori dal workspace e usa le parti provate li';
2. la finestra apre la pagina del tablet, presa dalle pagine del guscio;
3. la pagina chiede solo comandi che il programma ha, e sente solo canali
   che qualcuno manda;
4. un invito aperto da fuori non abbina da solo: ci vuole chi preme;
5. quello che si scrive sul dispositivo entra nella pagina come testo, e la
   pagina sta ferma sullo schermo, in verticale e in orizzontale;
6. la pagina sa dire a parole ogni stato dell'orb;
7. le frasi della pagina ci sono anche in inglese;
8. l'orb, che sul tablet e' grande, si regola da solo su quanti pixel
   disegnare (D451);
9. la finestra fa di un tablet una cosa che e' solo NOVA, e lo script che lo
   prepara spegne senza cancellare e non tocca cio' che serve (D452);
10. un capo che sparisce senza salutare si nota (D452);
11. il tablet si usa a voce: c'e' solo l'orb, e a riposo e' a riposo (D452).
"""
import json
import re
import sys
from pathlib import Path

RADICE = Path(__file__).resolve().parents[2]
sys.stdout.reconfigure(encoding="utf-8", errors="replace")

TABLET = RADICE / "core" / "tablet"
GUSCIO = RADICE / "core" / "crates" / "nova-shell"
PAGINA = (GUSCIO / "ui" / "tablet.html").read_text(encoding="utf-8")
LIB = (TABLET / "src" / "lib.rs").read_text(encoding="utf-8")
CARGO = (TABLET / "Cargo.toml").read_text(encoding="utf-8")
CONF = json.loads((TABLET / "tauri.conf.json").read_text(encoding="utf-8"))
VISTA = (RADICE / "core" / "crates" / "nova-proto" / "src" / "vista.rs").read_text(encoding="utf-8")
INVITO = (RADICE / "core" / "crates" / "nova-portale" / "src" / "invito.rs").read_text(encoding="utf-8")
LINGUE_JS = (GUSCIO / "ui" / "lingue.js").read_text(encoding="utf-8")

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


print("\n1. il programma sta fuori dal workspace, e usa le parti provate li'")
workspace = (RADICE / "core" / "Cargo.toml").read_text(encoding="utf-8")
controlla("non e' fra i membri del workspace di core", "tablet" not in workspace)
controlla("ha un workspace suo", re.search(r"^\[workspace\]$", CARGO, re.M) is not None)
controlla("il canale e' quello di nova-portale",
          'nova-portale = { path = "../crates/nova-portale" }' in CARGO
          and "use nova_portale::cliente::{self, Abbinamento, Collegamento};" in LIB)
controlla("e cio' che mostra e' quello di nova-proto",
          'nova-proto = { path = "../crates/nova-proto" }' in CARGO
          and "t.gira(&app, &evento.topic, &evento.dati)" in LIB
          and "for (canale, messaggio) in per_la_pagina(topic, dati)" in LIB
          and '"topics": ARGOMENTI_DI_UNO_SCHERMO' in LIB)

print("\n2. la finestra apre la pagina del tablet, fra le pagine del guscio")
controlla("le pagine sono quelle del guscio",
          CONF["build"]["frontendDist"] == "../crates/nova-shell/ui"
          and (TABLET / CONF["build"]["frontendDist"] / "tablet.html").is_file())
finestre = CONF["app"]["windows"]
controlla("una finestra sola, sulla pagina del tablet",
          len(finestre) == 1 and finestre[0]["url"] == "tablet.html", str(finestre))
controlla("la pagina ha il ponte col programma", CONF["app"]["withGlobalTauri"] is True)
permessi = json.loads((TABLET / "capabilities" / "default.json").read_text(encoding="utf-8"))
controlla("e il permesso di sentire gli eventi: senza, in Tauri 2 e' negato in silenzio",
          "core:event:default" in permessi["permissions"]
          and finestre[0]["label"] in permessi["windows"], str(permessi))
for modulo in ("orb.js", "markdown.js", "lingue.js", "tema.css"):
    controlla(f"usa {modulo} del guscio",
              modulo in PAGINA and (GUSCIO / "ui" / modulo).is_file())

print("\n3. comandi e canali: la pagina chiede e sente solo quello che c'e'")
blocco = LIB[LIB.index("generate_handler!["):]
comandi = set(re.findall(r"\b([a-z_]+)\b", blocco[blocco.index("[") + 1:blocco.index("]")]))
chiesti = set(re.findall(r"invoke\('([a-z_]+)'", PAGINA))
controlla("la pagina chiede dei comandi", len(chiesti) >= 4, str(chiesti))
controlla("e il programma li ha tutti", chiesti <= comandi, str(chiesti - comandi))
controlla("nessun comando che la pagina non usa", comandi <= chiesti, str(comandi - chiesti))
for comando in sorted(comandi):
    controlla(f"  «{comando}» e' un comando",
              re.search(rf"#\[tauri::command\]\s*(async )?fn {comando}\(", LIB) is not None)
sentiti = set(re.findall(r"ascolta\?\.\('(nova://[a-z]+)'", PAGINA))
mandati = set(re.findall(r'"(nova://[a-z]+)"', LIB)) | set(re.findall(r'\("(nova://[a-z]+)"', VISTA))
controlla("la pagina sente dei canali", len(sentiti) >= 5, str(sentiti))
controlla("e ognuno lo manda qualcuno", sentiti <= mandati, str(sentiti - mandati))

print("\n4. un invito aperto da fuori non abbina da solo")
inizio = re.search(r'pub const INIZIO: &str = "([a-z]+)://([a-z]+)\?";', INVITO)
controlla("l'invito comincia con uno schema e un nome", inizio is not None)
schema, nome = (inizio.group(1), inizio.group(2)) if inizio else ("", "")
mobile = CONF["plugins"]["deep-link"]["mobile"]
controlla("il programma si apre con gli inviti, e solo con quelli",
          mobile == [{"scheme": [schema], "host": nome}], str(mobile))
arriva = LIB[LIB.index("fn arriva("):LIB.index("#[cfg_attr(mobile")]
controlla("un indirizzo che non e' un invito si butta", "if Invito::leggi(indirizzo).is_err()" in arriva)
controlla("e un invito si tiene per la pagina, senza abbinare",
          "CANALE_INVITO" in arriva and "abbina" not in arriva, arriva)
controlla("l'abbinamento lo chiede solo la pagina", LIB.count("cliente::abbina(") == 1
          and "cliente::abbina(" in LIB[LIB.index("async fn abbina("):LIB.index("async fn parla(")])
controlla("e nella pagina solo il bottone", PAGINA.count("invoke('abbina'") == 1
          and "invoke('abbina'" in PAGINA[PAGINA.index("$('btnAbbina').onclick"):
                                          PAGINA.index("/* Scrivere a NOVA. */")])
arrivo = PAGINA[PAGINA.index("function arrivaInvito"):PAGINA.index("$('invito').addEventListener")]
controlla("l'invito arrivato riempie il campo e fa leggere dove porta",
          "$('invito').value = testo" in arrivo and "guardaInvito()" in arrivo
          and "invoke('abbina'" not in arrivo)
controlla("il bottone nasce spento, e si accende solo con un invito che si legge",
          'id="btnAbbina" disabled' in PAGINA and "invoke('leggi_invito'" in PAGINA)
controlla("un dispositivo che il PC non riconosce piu' butta l'abbinamento",
          re.search(r"Err\(e\) if e\.to_string\(\) == NON_ABBINATO => \{\s*"
                    r"let _ = Abbinamento::dimentica\(&t\.file\);", LIB) is not None)

print("\n5. quello che si scrive sul dispositivo entra come testo")
controlla("solo quello che dice NOVA passa dal markdown",
          "if(da === 'nova') bolla.innerHTML = rendi(pulisci(testo));" in PAGINA
          and "else bolla.textContent = testo;" in PAGINA)
controlla("e non c'e' altro HTML scritto dalla pagina", PAGINA.count("innerHTML") == 1)

print("\n5b. la pagina sta ferma, in verticale e in orizzontale")
# Il 27 novembre, col tablet in orizzontale, aperta e chiusa la tastiera la
# pagina e' rimasta spostata e l'orb fuori dallo schermo: provata solo in
# verticale.
controlla("la pagina sta ferma sullo schermo: la tastiera non la porta via",
          re.search(r"body\{position:fixed;inset:0;", PAGINA) is not None
          and "html{overflow:hidden}" in PAGINA)
controlla("e se il sistema la sposta lo stesso, torna a posto",
          "window.addEventListener('scroll', fermo)" in PAGINA
          and "window.visualViewport?.addEventListener('resize', fermo)" in PAGINA
          and "window.scrollTo(0, 0)" in PAGINA)
orizzontale = PAGINA[PAGINA.index("@media (orientation:landscape){"):PAGINA.index("</style>")]
controlla("in orizzontale l'orb sta di fianco al discorso, non sopra",
          "body{flex-direction:row}" in orizzontale and "#scena{flex:0 0 38vw" in orizzontale)
controlla("e il discorso, il campo e l'invito stanno insieme nell'altra meta'",
          re.search(r'<div id="lato">\s*<section id="abbina">', PAGINA) is not None
          and re.search(r"</form>\s*</div>", PAGINA) is not None
          and "#lato{flex:1 1 auto;min-width:0;min-height:0;" in PAGINA)
controlla("una pagina che si apre gia' collegata non dice «cerco il PC»",
          "metti(collegato ? (l?.orb || 'spento') : 'spento');" in PAGINA
          and ": !collegato ? T('cerco il PC…')" in PAGINA)
controlla("appena abbinato non si apre la tastiera da sola",
          "const appenaAbbinato = !abbinato && !!l?.abbinato;" in PAGINA
          and "if(appenaAbbinato) document.activeElement?.blur?.();" in PAGINA)

print("\n6. la pagina sa dire a parole ogni stato dell'orb")
fn = VISTA[VISTA.index("pub fn stato_da_evento"):VISTA.index("pub fn righe_per_la_chat")]
stati = set(re.findall(r'=> Some\("(\w+)"\)', fn))
detto = PAGINA[PAGINA.index("const DETTO = {"):PAGINA.index("};", PAGINA.index("const DETTO = {"))]
detti = set(re.findall(r"(\w+): '", detto))
controlla("gli stati che arrivano sono almeno sei", len(stati) >= 6, str(stati))
controlla("e la pagina li dice tutti", stati <= detti, str(stati - detti))

print("\n7. le frasi della pagina ci sono anche in inglese")
frasi = [f for _, f in re.findall(r"""T\((['"])(.+?)\1\)""", PAGINA)]
frasi += re.findall(r": '([^']+)'", detto)
frasi += [m for m in re.findall(r"<h2>([^<]+)</h2>", PAGINA)]
frasi += [m for m in re.findall(r"<p>([^<]+)</p>", PAGINA)]
frasi += re.findall(r'placeholder="([^"…]+)"', PAGINA) + re.findall(r'aria-label="([^"]+)"', PAGINA)
frasi += re.findall(r'<button[^>]*>([^<]+)</button>', PAGINA)
# Quello che il programma dice alla pagina quando il PC non lo riconosce.
frasi += re.findall(r'pub const NON_ABBINATO: &str = "([^"]+)";',
                    (RADICE / "core" / "crates" / "nova-portale" / "src" / "saluto.rs").read_text(encoding="utf-8"))
frasi = sorted(set(frasi))
controlla("le frasi della pagina ci sono", len(frasi) >= 15, str(len(frasi)))
for frase in frasi:
    chiave = frase.replace("\\'", "'")
    controlla(f"  e in inglese: «{chiave[:40]}»",
              f"'{chiave}':" in LINGUE_JS or f'"{chiave}":' in LINGUE_JS)

print("\n8. l'orb si regola da solo su quanti pixel disegnare (D451)")
# Il 28 novembre sul Tab A8 l'orb, grande mezzo schermo, andava a 5,5
# fotogrammi al secondo: ogni pixel costa caro, e la scheda video di un
# tablet non e' quella del PC. Misurato li': il tempo va coi pixel.
import shutil                                                    # noqa: E402
import subprocess                                                # noqa: E402
import tempfile                                                  # noqa: E402
ORB = (GUSCIO / "ui" / "orb.js").read_text(encoding="utf-8")
controlla("la pagina del tablet lo chiede", "creaOrb($('orb'), { fluido: true, " in PAGINA)
altre = [f.name for f in sorted((GUSCIO / "ui").glob("*.html"))
         if f.name != "tablet.html" and "fluido" in f.read_text(encoding="utf-8-sig")]
controlla("le pagine del PC no: li' l'orb e' piccolo e resta com'era", not altre, str(altre))
controlla("chi non lo chiede disegna tutti i pixel",
          "const fluido = !!opzioni.fluido;" in ORB and "    if (fluido && passati < PAUSA_MS) {" in ORB
          and "let scala = 1," in ORB)
controlla("la scala entra nel lato del canvas, non nella sua misura sulla pagina",
          "const dpr = Math.max(1, Math.min(2, window.devicePixelRatio || 1)) * scala;" in ORB
          and "canvas.style" not in ORB)
node = shutil.which("node")
if node is None:
    print("  [--] senza node la regola non si prova qui: resta il sorgente")
else:
    with tempfile.TemporaryDirectory() as tmp:
        prova = Path(tmp) / "scala.mjs"
        prova.write_text(
            "const m = await import(" + json.dumps((GUSCIO / "ui" / "orb.js").as_uri()) + ");\n"
            # Il Tab A8 come misurato: 182 ms a lato pieno, il tempo va col
            # quadrato del lato, e lo schermo ne mostra uno ogni 16,7 ms.
            "const tempo = s => Math.max(16.7, Math.ceil(182 * s * s / 16.7) * 16.7);\n"
            "let s = 1; const passi = [];\n"
            "for (let i = 0; i < 10; i++) { const t = tempo(s); passi.push([s, t]); s = m.scalaPer(s, t); }\n"
            "console.log(JSON.stringify({ passi, minima: m.SCALA_MINIMA, lento: m.FOTOGRAMMA_LENTO_MS,\n"
            "  fermo: m.scalaPer(0.5, 30), su: m.scalaPer(0.5, 16.7), pieno: m.scalaPer(1, 16.7),\n"
            "  quasi: m.scalaPer(0.95, 16.7), fondo: m.scalaPer(0.21, 900), nan: m.scalaPer(0.7, NaN),\n"
            "  zero: m.scalaPer(0.7, 0) }));\n", encoding="utf-8")
        r = subprocess.run([node, str(prova)], capture_output=True, text=True, timeout=60)
    try:
        v = json.loads(r.stdout)
    except ValueError:
        v = None
    controlla("la regola si prova con node", v is not None, (r.stderr or r.stdout)[-300:])
    if v is not None:
        passi = v["passi"]
        controlla("da 182 ms a fotogramma scende subito a una grana che ci sta",
                  passi[0] == [1, 183.7] and 0.3 < passi[1][0] < 0.45 and passi[1][1] <= v["lento"],
                  str(passi[:2]))
        controlla("e li' resta: la grana non cambia di continuo",
                  all(p == passi[1] for p in passi[1:]), str(passi))
        controlla("fra lento e svelto non si tocca niente", v["fermo"] == 0.5)
        controlla("col margine risale, un po' alla volta, e mai oltre il lato pieno",
                  abs(v["su"] - 0.6) < 1e-9 and v["pieno"] == 1 and v["quasi"] == 1, str(v))
        controlla("non scende sotto il minimo, nemmeno su una scheda lentissima",
                  v["fondo"] == v["minima"] == 0.2, str(v))
        controlla("una misura che non c'e' non cambia niente", v["nan"] == 0.7 and v["zero"] == 0.7)

print("\n9. un tablet che e' solo NOVA: la finestra, e lo script che lo prepara (D452)")
ANDROID = TABLET / "gen" / "android"
MANIFESTO = (ANDROID / "app" / "src" / "main" / "AndroidManifest.xml").read_text(encoding="utf-8")
FINESTRA = (ANDROID / "app" / "src" / "main" / "java" / "io" / "nova" / "tablet"
            / "MainActivity.kt").read_text(encoding="utf-8")
ignorati = (RADICE / ".gitignore").read_text(encoding="utf-8").splitlines()
controlla("il progetto Android e' nel repository: ha il manifesto e la finestra di NOVA",
          "core/tablet/gen/" not in ignorati and "core/tablet/gen/schemas/" in ignorati
          and "core/tablet/target/" in ignorati)
principale = MANIFESTO[MANIFESTO.index("<intent-filter>"):MANIFESTO.index("</intent-filter>")]
controlla("NOVA puo' essere la schermata di casa",
          "android.intent.action.MAIN" in principale
          and '<category android:name="android.intent.category.HOME" />' in principale
          and '<category android:name="android.intent.category.DEFAULT" />' in principale
          and '<category android:name="android.intent.category.LAUNCHER" />' in principale)
controlla("a tutto schermo: le barre si nascondono, e ogni volta che torna in primo piano",
          "barre.hide(WindowInsetsCompat.Type.systemBars())" in FINESTRA
          and re.search(r"override fun onWindowFocusChanged\(hasFocus: Boolean\) \{\s*"
                        r"super\.onWindowFocusChanged\(hasFocus\)\s*if \(hasFocus\) \{\s*nascondiLeBarre\(\)",
                        FINESTRA) is not None)
controlla("lo schermo resta acceso solo sotto carica",
          "tieniAcceso(sottoCarica())" in FINESTRA
          and "tieniAcceso(intento?.action == Intent.ACTION_POWER_CONNECTED)" in FINESTRA
          and "addAction(Intent.ACTION_POWER_DISCONNECTED)" in FINESTRA
          and "else window.clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)" in FINESTRA
          and FINESTRA.count("addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)") == 1)
controlla("con la tastiera la pagina si stringe invece di scorrere via",
          'android:windowSoftInputMode="adjustResize"' in MANIFESTO
          and "margini.getInsets(WindowInsetsCompat.Type.ime()).bottom" in FINESTRA)

PREPARA = (TABLET / "prepara.sh").read_text(encoding="utf-8")
controlla("lo script di preparazione ha gli a capo di Unix: gira sul tablet", "\r" not in PREPARA)
elenco = PREPARA[PREPARA.index('DA_SPEGNERE="') + len('DA_SPEGNERE="'):PREPARA.index('\n"\n\nelenco()')]
nomi = [r.split("#")[0].strip() for r in elenco.splitlines()]
nomi = [n for n in nomi if n]
controlla("l'elenco di cosa spegnere si legge", len(nomi) > 80, str(len(nomi)))
controlla("sono nomi di pacchetti, uno per riga",
          all(re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*(\.[A-Za-z0-9_]+)+", n) for n in nomi),
          str([n for n in nomi if not re.fullmatch(r"[A-Za-z][A-Za-z0-9_]*(\.[A-Za-z0-9_]+)+", n)]))
controlla("nessuno due volte", len(nomi) == len(set(nomi)),
          str(sorted({n for n in nomi if nomi.count(n) > 1})))
# Quello senza cui il tablet non mostra NOVA, non si scrive o non parte.
INTOCCABILI = ("com.google.android.webview", "com.samsung.android.honeyboard", "com.android.systemui",
               "com.android.settings", "com.android.shell", "com.android.providers.settings",
               "com.android.bluetooth", "com.google.android.permissioncontroller",
               "com.google.android.packageinstaller", "com.sec.android.app.camera", "io.nova.tablet")
toccati = [n for n in nomi if n in INTOCCABILI or "knox" in n.replace("knox.analytics", "")
           or n.startswith("com.samsung.android.kgclient") or "networkstack" in n or ".wifi." in n]
controlla("non spegne il WebView, la tastiera, le Impostazioni, il sistema, ne' Knox", not toccati,
          str(toccati))
fa = PREPARA[PREPARA.index('if ! fra "$PRESENTI" "$NOVA"; then'):]
controlla("senza NOVA installata non fa niente",
          re.search(r'if ! fra "\$PRESENTI" "\$NOVA"; then\s*echo [^\n]+\s*exit 1', fa) is not None)
controlla("spegne, non cancella: e quello che non si lascia spegnere lo toglie solo a questo utente",
          'pm disable-user --user 0 "$p"' in fa and 'pm uninstall -k --user 0 "$p"' in fa
          and "pm uninstall --user" not in fa and "rm -" not in PREPARA)
casa = fa[fa.index("cmd package set-home-activity"):]
controlla("la schermata di casa di Samsung si spegne per ultima, e solo se NOVA ha preso il suo posto",
          re.search(r'if \[ "\$casa" = "\$NOVA/\.MainActivity" \]; then\s*'
                    r'pm disable-user --user 0 "\$CASA_DI_SAMSUNG"', casa) is not None
          and fa.count('"$CASA_DI_SAMSUNG"') == 1
          and re.search(r"else\s*echo [^\n]+\s*exit 1\s*fi", casa) is not None)
indietro = PREPARA[PREPARA.index('if [ "$1" = "indietro" ]; then'):PREPARA.index('if ! fra "$PRESENTI" "$NOVA"')]
controlla("«indietro» riaccende tutto e rimette la schermata di casa di Samsung",
          'pm enable "$CASA_DI_SAMSUNG"' in indietro and 'pm enable "$p"' in indietro
          and 'cmd package install-existing --user 0 "$p"' in indietro
          and "cmd package set-home-activity" in indietro)
sh = shutil.which("sh")
if sh is None:
    print("  [--] senza sh la sintassi dello script non si prova qui")
else:
    r = subprocess.run([sh, "-n", str(TABLET / "prepara.sh")], capture_output=True, text=True, timeout=30)
    controlla("lo script si legge senza errori di sintassi", r.returncode == 0, r.stderr[-300:])

print("\n10. un capo che sparisce senza salutare si nota (D452)")
PORTALE_RS = (RADICE / "core" / "crates" / "nova-core" / "src" / "portale.rs").read_text(encoding="utf-8")
TLS_RS = (RADICE / "core" / "crates" / "nova-portale" / "src" / "tls.rs").read_text(encoding="utf-8")
accetta = PORTALE_RS[PORTALE_RS.index("ascolto.accept()"):PORTALE_RS.index("soglia.accogli(&mut canale)")]
controlla("il PC tiene d'occhio ogni collegamento che accetta, prima del saluto",
          "nova_portale::tls::tieni_d_occhio(&tcp)" in accetta)
collega = TLS_RS[TLS_RS.index("pub async fn collega("):TLS_RS.index("#[cfg(test)]")]
controlla("e il dispositivo tiene d'occhio il PC", "tieni_d_occhio(&tcp)" in collega)

print("\n11. a voce: sullo schermo c'e' solo l'orb, e a riposo e' a riposo (D452)")
# Il 28 novembre Gio: il tablet si usa a voce, e finche' nessuno tocca lo
# schermo ci dev'essere solo l'orb al centro. E a riposo l'orb era quello
# sveglio: a ogni collegamento il programma metteva «quiete» senza chiedere
# al PC in che fase fosse la voce.
controlla("il resto della pagina si nasconde, e l'orb va al centro",
          "body.solo-orb #lato{display:none}" in PAGINA
          and "body.solo-orb #scena{flex:1 1 auto;justify-content:center" in PAGINA)
controlla("un tocco sull'orb fa comparire il discorso, un altro lo toglie",
          "$('scena').addEventListener('click', () => soloOrb(!document.body.classList.contains('solo-orb')));"
          in PAGINA)
solo = PAGINA[PAGINA.index("function soloOrb(si){"):PAGINA.index("/* Il filo col PC")]
controlla("dopo mezzo minuto senza toccare torna solo l'orb, ma non mentre si scrive",
          "const TORNA_SOLO_DOPO_MS = 30000;" in PAGINA
          and "else tornaSolo = setTimeout(seFermoTornaSolo, TORNA_SOLO_DOPO_MS);" in solo
          and "if(scrive) tornaSolo = setTimeout(seFermoTornaSolo, TORNA_SOLO_DOPO_MS);" in solo)
controlla("da abbinare l'invito si vede sempre",
          "document.body.classList.toggle('solo-orb', si && abbinato);" in solo
          and "if(!abbinato) return;" in solo
          and "if(appenaAbbinato || !abbinato) soloOrb(abbinato);" in PAGINA)
controlla("a riposo sotto l'orb non c'e' scritto niente",
          "const SENZA_PAROLE = new Set(['spento', 'quiete']);" in PAGINA
          and "passo || (SENZA_PAROLE.has(stato) ? '' : T(DETTO[stato] || stato))" in PAGINA)
controlla("appena collegato il programma chiede al PC in che fase e' la voce",
          '"name": "voce.fase"' in LIB and 't.gira(&app, "voce.fase", &json!({ "fase": fase }));' in LIB
          and 'emit("nova://stato", json!({ "stato": "quiete" }))' not in LIB)
controlla("e la voce che dorme e' l'orb spento, come sul PC",
          re.search(r'"voce\.fase" => match[^}]*Some\("dormiente"\) \| Some\("in_pausa"\) => Some\("spento"\)',
                    VISTA, re.S) is not None)
controlla("il programma tiene l'ultimo stato dell'orb per la pagina che si apre dopo",
          'linea["orb"] = json!(*self.orb.lock().unwrap());' in LIB
          and "t.linea_con_l_orb()" in LIB)
# Il D452 a riposo disegnava l'orb un fotogramma ogni 120 ms: il D454 l'ha
# tolto, e le sue prove stanno al punto 14.

print("\n12. l'orb alleggerito: piu' nitido, e piu' grande (D453)")
# Il 28 novembre Gio, dell'orb sul tablet: «si e' fluido ma la qualita' e'
# pessima», e «riduciamo solo in numero di particelle e basta». Disegnare meno pixel
# (D451) teneva i fotogrammi a spese della nitidezza: qui si alleggerisce il
# disegno, e nello stesso tempo ci stanno piu' pixel.
controlla("la pagina del tablet chiede il disegno leggero: 14 passi, 2 strati",
          "const PASSI_SUL_TABLET = 14, STRATI_SUL_TABLET = 2;" in PAGINA
          and "creaOrb($('orb'), { fluido: true, passi: PASSI_SUL_TABLET, strati: STRATI_SUL_TABLET });"
          in PAGINA)
chiamate = {f.name: re.findall(r"(?<!function )creaOrb\(([^;]*)\);", f.read_text(encoding="utf-8-sig"))
            for f in sorted((GUSCIO / "ui").glob("*.html"))}
chiamate = {n: c for n, c in chiamate.items() if c}
controlla("le pagine con l'orb si trovano", len(chiamate) >= 5 and "tablet.html" in chiamate,
          str(sorted(chiamate)))
controlla("sul PC l'orb resta quello di Gio: nessun'altra pagina chiede passi o strati",
          not [n for n, c in chiamate.items()
               if n != "tablet.html" and any("passi" in x or "strati" in x for x in c)], str(chiamate))
controlla("l'orb compila il disegno che gli chiedono, e senza richieste quello pieno",
          "compila(gl, gl.FRAGMENT_SHADER, disegno({ passi: opzioni.passi, strati: opzioni.strati }))" in ORB
          and "compila(gl, gl.FRAGMENT_SHADER, FRAG)" not in ORB)
controlla("solo l'orb: grande quasi quanto lo schermo, e in una misura sola",
          "body.solo-orb #orb{width:min(90vw,90vh);height:min(90vw,90vh)}" in PAGINA
          and PAGINA.count("body.solo-orb #orb{") == 1)
controlla("le parole stanno sopra il fondo dell'orb: l'orb resta al centro esatto",
          "body.solo-orb #scena{flex:1 1 auto;justify-content:center;padding:0;position:relative}" in PAGINA
          and "body.solo-orb #detto{position:absolute;left:0;right:0;bottom:7vh;margin:0}" in PAGINA
          and "body.solo-orb #linea{position:absolute;left:0;right:0;bottom:3.5vh;margin:0}" in PAGINA)
if node is None:
    print("  [--] senza node il disegno leggero non si prova qui: resta il sorgente")
else:
    with tempfile.TemporaryDirectory() as tmp:
        prova = Path(tmp) / "disegno.mjs"
        prova.write_text(
            "const m = await import(" + json.dumps((GUSCIO / "ui" / "orb.js").as_uri()) + ");\n"
            "const pieno = m.disegno();\n"
            "const righe = s => s.split('\\n');\n"
            "const diverse = s => { const a = righe(pieno), b = righe(s);\n"
            "  return { tolte: a.filter(r => !b.includes(r)), messe: b.filter(r => !a.includes(r)) }; };\n"
            "const uguale = o => m.disegno(o) === pieno;\n"
            "console.log(JSON.stringify({ pieno, passi: m.PASSI_PIENI, strati: m.STRATI_PIENI, minimi: m.PASSI_MINIMI,\n"
            "  detti: uguale({ passi: 56, strati: 4 }), vuoto: uguale({}), assenti: uguale({ passi: undefined, strati: undefined }),\n"
            "  nulli: uguale({ passi: null, strati: null }), troppi: uguale({ passi: 1000, strati: 9 }),\n"
            "  storti: uguale({ passi: 'x', strati: NaN }),\n"
            "  tablet: diverse(m.disegno({ passi: 14, strati: 2 })), tre: diverse(m.disegno({ passi: 16, strati: 3 })),\n"
            "  soloPassi: diverse(m.disegno({ passi: 28 })), fondo: diverse(m.disegno({ passi: 1, strati: 0 })),\n"
            "  tondi: m.disegno({ passi: 13.6, strati: 2.4 }) === m.disegno({ passi: 14, strati: 2 }) }));\n",
            encoding="utf-8")
        r = subprocess.run([node, str(prova)], capture_output=True, text=True, timeout=60)
    try:
        v = json.loads(r.stdout)
    except ValueError:
        v = None
    controlla("il disegno si prova con node", v is not None, (r.stderr or r.stdout)[-300:])
    if v is not None:
        pieno = v["pieno"]
        controlla("il disegno pieno e' quello di Gio: 56 passi, 4 strati, e niente di aggiunto",
                  v["passi"] == 56 and v["strati"] == 4
                  and pieno.count("const int   STEPS = 56;") == 1
                  and pieno.count("for (int i = 0; i < 4; i++){") == 1
                  and "  return v;\n}" in pieno and "guscio" not in pieno
                  and "float shellN = fbm(dir * 3.0 + vec3(0.0, 0.0, cyc));" in pieno
                  and pieno in ORB)
        controlla("senza richieste, o con richieste che non sono numeri, e' il disegno pieno",
                  v["detti"] and v["vuoto"] and v["assenti"] and v["nulli"] and v["troppi"] and v["storti"],
                  str({k: v[k] for k in ("detti", "vuoto", "assenti", "nulli", "troppi", "storti")}))
        ONDA = ["      float guscio = exp(-pow((r - waveR) / 0.045, 2.0)) * waveA;",
                "      float wave = 0.0;",
                "      if (guscio > 0.0005) wave = guscio * (0.4 + 0.9 * fbm(dir * 3.0 + vec3(0.0, 0.0, cyc))) * 3.0;"]
        ONDA_PIENA = ["      float shellN = fbm(dir * 3.0 + vec3(0.0, 0.0, cyc));",
                      "      float wave = exp(-pow((r - waveR) / 0.045, 2.0)) * waveA * (0.4 + 0.9 * shellN) * 3.0;"]

        def cambia_solo(d, passi, strati, fattore):
            tolte = ["    const int   STEPS = 56;"] + (
                ["  for (int i = 0; i < 4; i++){", "  return v;"] if strati != 4 else []) + ONDA_PIENA
            messe = [f"    const int   STEPS = {passi};"] + (
                [f"  for (int i = 0; i < {strati}; i++){{", f"  return v * {fattore};"] if strati != 4 else []) + ONDA
            return sorted(d["tolte"]) == sorted(tolte) and sorted(d["messe"]) == sorted(messe)
        # Meno strati sommano meno (0,75 invece di 0,9375 con due): la somma
        # si riporta a quella di quattro, se no le striature si diradano.
        controlla("quello del tablet cambia solo i passi, gli strati e l'onda d'urto",
                  cambia_solo(v["tablet"], 14, 2, "1.25000"), str(v["tablet"]))
        controlla("con tre strati la somma si riporta a quella di quattro",
                  cambia_solo(v["tre"], 16, 3, "1.07143"), str(v["tre"]))
        controlla("chi chiede solo meno passi tiene i quattro strati",
                  cambia_solo(v["soloPassi"], 28, 4, ""), str(v["soloPassi"]))
        controlla("sotto otto passi e uno strato non si scende",
                  v["minimi"] == 8 and cambia_solo(v["fondo"], 8, 1, "1.87500"), str(v["fondo"]))
        controlla("i numeri con la virgola si arrotondano", v["tondi"] is True)

print("\n13. l'orb grande non resta inchiodato al lato pieno (D453)")
# Provando l'orb grande col disegno pieno, il 28 novembre sul Tab A8: 1080
# pixel di lato, 590 ms a fotogramma, 1,7 al secondo, e li' restava. La
# regola del D451 scartava i fotogrammi oltre il mezzo secondo come pause
# (la pagina nascosta), e cosi' non ne contava nessuno.
controlla("un fotogramma lungo da solo e' una pausa, tre di fila sono la scheda video",
          "export const PAUSA_MS = 500;" in ORB and "export const LUNGHI_DI_FILA = 3;" in ORB
          and "} else if (fluido && ++lunghi >= LUNGHI_DI_FILA) {" in ORB)
if node is None:
    print("  [--] senza node l'orb non si accende qui: resta il sorgente")
else:
    with tempfile.TemporaryDirectory() as tmp:
        prova = Path(tmp) / "inchiodato.mjs"
        prova.write_text(
            # Un browser finto quanto basta: un canvas, una scheda video che
            # dice sempre di si', e i fotogrammi che li chiama la prova.
            "let adesso = 1000, prossimo = null, disegni = 0;\n"
            "const gl = new Proxy({}, { get: (_, k) => k === 'drawArrays' ? () => { disegni++; } : () => true });\n"
            "globalThis.window = { devicePixelRatio: 1.5, addEventListener() {}, removeEventListener() {},\n"
            "  matchMedia: () => ({ matches: false }) };\n"
            "globalThis.ResizeObserver = class { observe() {} disconnect() {} };\n"
            "globalThis.requestAnimationFrame = f => { prossimo = f; return 1; };\n"
            "globalThis.cancelAnimationFrame = () => {};\n"
            "Object.defineProperty(globalThis, 'performance', { value: { now: () => adesso }, configurable: true });\n"
            "const m = await import(" + json.dumps((GUSCIO / "ui" / "orb.js").as_uri()) + ");\n"
            "// `msAlPieno`: quanto dura un fotogramma a 1080 pixel di lato; il tempo va coi pixel,\n"
            "// e lo schermo ne mostra uno ogni 16,7 ms. `pause`: a quali fotogrammi la pagina\n"
            "// resta nascosta per dieci secondi.\n"
            "function giro(msAlPieno, opzioni, fotogrammi, pause = [], stato = 'parlo') {\n"
            "  const canvas = { clientWidth: 720, clientHeight: 720, width: 0, height: 0, getContext: () => gl,\n"
            "    getBoundingClientRect: () => ({ left: 0, top: 0, width: 720, height: 720 }) };\n"
            "  disegni = 0;\n"
            "  const orb = m.creaOrb(canvas, opzioni); orb.stato(stato);\n"
            "  const tempo = () => Math.max(16.7, Math.ceil(msAlPieno * (canvas.width / 1080) ** 2 / 16.7) * 16.7);\n"
            "  const lati = [canvas.width];\n"
            "  for (let i = 0; i < fotogrammi; i++) {\n"
            "    adesso += pause.includes(i) ? 10000 : tempo();\n"
            "    const f = prossimo; prossimo = null; f(adesso);\n"
            "    if (canvas.width !== lati[lati.length - 1]) lati.push(canvas.width);\n"
            "  }\n"
            "  const fine = { lati, tempo: tempo(), disegni, ...orb.quantoDisegna() };\n"
            "  orb.ferma();\n"
            "  return fine;\n"
            "}\n"
            "console.log(JSON.stringify({\n"
            "  pieno: giro(590, { fluido: true }, 400),\n"
            "  primi: giro(590, { fluido: true }, 2),\n"
            "  terzo: giro(590, { fluido: true }, 3),\n"
            "  lento: giro(182 * (1080 / 576) ** 2 * 0.75, { fluido: true }, 400),\n"
            "  pausa: giro(16.7, { fluido: true }, 200, [50]),\n"
            "  duePause: giro(16.7, { fluido: true }, 200, [50, 51]),\n"
            "  senza: giro(590, {}, 30),\n"
            "  lentissimo: giro(20000, { fluido: true }, 400),\n"
            "  riposo: giro(16.7, { fluido: true }, 300, [], 'spento'),\n"
            "  sveglio: giro(16.7, { fluido: true }, 300),\n"
            "  riposoLento: giro(182 * (1080 / 576) ** 2 * 0.75, { fluido: true }, 400, [], 'spento'),\n"
            "  riposoSenza: giro(16.7, {}, 300, [], 'spento'),\n"
            "}));\n", encoding="utf-8")
        r = subprocess.run([node, str(prova)], capture_output=True, text=True, timeout=60)
    try:
        v = json.loads(r.stdout)
    except ValueError:
        v = None
    controlla("l'orb si accende in un browser finto", v is not None, (r.stderr or r.stdout)[-400:])
    if v is not None:
        controlla("parte dal lato pieno: 720 punti su uno schermo a 1,5 sono 1080 pixel",
                  v["pieno"]["lati"][0] == 1080 and v["primi"]["lati"] == [1080], str(v["primi"]))
        controlla("a 590 ms a fotogramma al terzo fotogramma scende: non resta li'",
                  len(v["terzo"]["lati"]) == 2 and v["terzo"]["lati"][1] < 300, str(v["terzo"]["lati"]))
        controlla("e scende a una grana che sta nei suoi fotogrammi, dove si ferma",
                  v["pieno"]["tarato"] is True and 18 <= v["pieno"]["tempo"] <= 40
                  and v["pieno"]["lati"] == v["terzo"]["lati"], str(v["pieno"]))
        controlla("sotto il mezzo secondo la regola e' quella di prima",
                  v["lento"]["tarato"] is True and 18 <= v["lento"]["tempo"] <= 40
                  and len(v["lento"]["lati"]) == 2, str(v["lento"]))
        controlla("una pausa, o due di fila, non cambiano niente",
                  v["pausa"]["lati"] == [1080] and v["duePause"]["lati"] == [1080]
                  and v["pausa"]["scala"] == 1, str([v["pausa"], v["duePause"]]))
        controlla("chi non chiede `fluido` resta al lato pieno comunque",
                  v["senza"]["lati"] == [1080] and v["senza"]["scala"] == 1, str(v["senza"]))
        controlla("su una scheda lentissima si ferma al minimo, senza girare in tondo",
                  abs(v["lentissimo"]["scala"] - 0.2) < 1e-9 and len(v["lentissimo"]["lati"]) == 2,
                  str(v["lentissimo"]))

print("\n14. a riposo l'orb gira come da sveglio (D454)")
# Il 28 novembre Gio, del tablet: «va a pochi fps». Misurato dal cavo: a
# riposo 7,4 fotogrammi al secondo, da sveglio da 30 a 43. Era il freno del
# D452, un fotogramma ogni 120 ms per risparmiare corrente. Gio ha scelto di
# toglierlo.
controlla("il freno a riposo non c'e' piu': nessuno stato ha una regola sua nel disegnare",
          "A_RIPOSO" not in ORB and "corrente === 'spento'" not in ORB
          and "if (fluido && passati < PAUSA_MS) {" in ORB)
if node is None:
    print("  [--] senza node l'orb non si accende qui: resta il sorgente")
elif v is not None:
    controlla("a riposo disegna ogni fotogramma, come da sveglio",
              v["riposo"]["disegni"] == 300 and v["sveglio"]["disegni"] == 300
              and v["riposoSenza"]["disegni"] == 300, str([v["riposo"], v["sveglio"]]))
    controlla("e a riposo trova la sua grana come da sveglio, su una scheda lenta",
              v["riposoLento"]["tarato"] is True and 18 <= v["riposoLento"]["tempo"] <= 40
              and v["riposoLento"]["lati"] == v["lento"]["lati"] and v["riposoLento"]["disegni"] == 400,
              str([v["riposoLento"], v["lento"]]))

print("\n15. l'orecchio: il microfono del tablet arriva al PC (D455)")
# Deciso con Gio il 28 novembre: sul tablet si parla, e ascoltano tutti e
# due, il PC e il tablet. Riconoscere la frase di risveglio resta al PC: il
# tablet apre il microfono e manda quello che sente.
VOCE_RS = (TABLET / "src" / "voce.rs").read_text(encoding="utf-8")
CRATES = RADICE / "core" / "crates"
VOCE_PORTALE = (CRATES / "nova-portale" / "src" / "voce.rs").read_text(encoding="utf-8")
SERVER_RS = (CRATES / "nova-core" / "src" / "server.rs").read_text(encoding="utf-8")
RISVEGLIO_RS = (CRATES / "nova-core" / "src" / "risveglio.rs").read_text(encoding="utf-8")
ORECCHI_RS = (CRATES / "nova-core" / "src" / "orecchi.rs").read_text(encoding="utf-8")
del_pc = re.search(r'^cpal = "([^"]+)"', (CRATES / "nova-voce" / "Cargo.toml").read_text(encoding="utf-8"), re.M)
del_tablet = re.search(r'^cpal = "([^"]+)"', CARGO, re.M)
controlla("fuori da Android il microfono usa la libreria del microfono del PC, alla stessa versione",
          del_pc is not None and del_tablet is not None and del_pc.group(1) == del_tablet.group(1),
          f"{del_pc and del_pc.group(1)} / {del_tablet and del_tablet.group(1)}")
controlla("ma non si porta dietro la voce del PC, coi suoi motori",
          re.search(r"^nova-voce\s*=", CARGO, re.M) is None and "nova_voce" not in LIB + VOCE_RS)
controlla("il programma dichiara che usa il microfono, e lo chiede a chi ha il tablet in mano",
          '<uses-permission android:name="android.permission.RECORD_AUDIO" />' in MANIFESTO
          and "chiediIlMicrofono()" in FINESTRA.split("override fun onCreate")[1].split("override fun")[0]
          and "requestPermissions(arrayOf(Manifest.permission.RECORD_AUDIO), RICHIESTA_DEL_MICROFONO)" in FINESTRA
          and "checkSelfPermission(Manifest.permission.RECORD_AUDIO) != PackageManager.PERMISSION_GRANTED"
          in FINESTRA)
controlla("lo script di preparazione gli da' il permesso dal cavo, dopo aver visto che NOVA c'e'",
          'pm grant "$NOVA" android.permission.RECORD_AUDIO' in fa)
controlla("i pezzi hanno una forma sola, che i due capi leggono uguale",
          'pub const METODO_DEL_PEZZO: &str = "voce/pezzo";' in VOCE_PORTALE
          and "pub const FREQUENZA_DEL_MICROFONO: u32 = 16_000;" in VOCE_PORTALE
          and "pub const MS_DI_UN_PEZZO: u32 = 100;" in VOCE_PORTALE
          and "filo.manda(METODO_DEL_PEZZO, da_mandare)" in VOCE_RS and "Pezzi::nuovo(" in VOCE_RS
          and "nova_portale::voce::leggi_il_pezzo(" in SERVER_RS)
controlla("il microfono manda senza aspettare risposta, e se il filo cade si chiude da solo",
          "if !filo.manda(METODO_DEL_PEZZO, da_mandare) && filo.e_chiuso() {" in VOCE_RS
          and "ferma.store(true, Ordering::SeqCst);" in VOCE_RS)
filo = LIB[LIB.index("async fn tieni_il_filo("):LIB.index("/// Com'e' il filo col PC, per la pagina che si apre.")]
controlla("si apre a filo teso e si chiude a filo caduto",
          re.search(r"let microfono = tauri::async_runtime::spawn\(tieni_il_microfono\(\s*app\.clone\(\),\s*"
                    r"t\.clone\(\),\s*c,\s*\)\);", filo) is not None
          and filo.index("tieni_il_microfono(") < filo.index("while let Some(evento) = eventi.recv().await {")
          < filo.index("microfono.abort();")
          and filo.count("tieni_il_microfono(") == 1 and filo.count("microfono.abort();") == 1)
tiene = LIB[LIB.index("async fn tieni_il_microfono("):LIB.index("/// Tiene il filo col PC, per sempre.")]
controlla("se non si apre lo dice alla pagina e riprova, senza riaprire il programma",
          "const RIPROVA_IL_MICROFONO: Duration = Duration::from_secs(5);" in LIB
          and 't.di_il_microfono(&app, false, &format!("{e:#}"))' in tiene
          and "tokio::time::sleep(RIPROVA_IL_MICROFONO)" in tiene and "filo.finito() => return" in tiene)
controlla("la pagina che si apre dopo lo trova col filo",
          'linea["microfono"] = self.microfono.lock().unwrap().clone();' in LIB
          and "mostraMicrofono(l?.microfono);" in PAGINA)
controlla("un microfono che non si apre sta scritto sotto l'orb",
          "el.textContent = sordo ? T('il microfono non si apre: non ti sento') : '';" in PAGINA
          and "const sordo = abbinato && collegato && !m?.aperto && !!m?.errore;" in PAGINA)
ospite = SERVER_RS[SERVER_RS.index("if req.method == nova_portale::voce::METODO_DEL_PEZZO {"):
                   SERVER_RS.index("// Il Claude Code di un Dot dice per chi lavora")]
controlla("il PC prende un microfono solo da un dispositivo del portale, mai dalla sua pipe",
          ospite.count("if let Some(o) = &ospite {") == 1
          and "crate::orecchi::arriva_da(&o.id, &o.nome, &campioni, senza_eco)" in ospite
          and "self.servi_finche(stream, taglio, None).await" in SERVER_RS
          and "servi_finche(canale, taglio, Some(ospite))" in
          (CRATES / "nova-core" / "src" / "portale.rs").read_text(encoding="utf-8"))
controlla("e quando il dispositivo esce il suo orecchio si chiude",
          re.search(r"if let \(true, Some\(o\)\) = \(ha_un_orecchio, &ospite\) \{\s*crate::orecchi::chiudi\(&o\.id\);",
                    SERVER_RS) is not None)
controlla("dal tablet si ascolta con la regola del microfono del PC",
          "nova_voce::ascolta_dai_raccolti(" in ORECCHI_RS
          and "Orecchio::Lontano(o) => o.ascolta(8.0, 20.0, silenzio, 16_000)," in RISVEGLIO_RS
          and "nova_voce::ascolta_con_attesa(mic.as_deref(), 8.0, 20.0, silenzio, 16_000)" in RISVEGLIO_RS)
ciclo = RISVEGLIO_RS[RISVEGLIO_RS.index("async fn ciclo("):RISVEGLIO_RS.index("#[cfg(test)]")]
controlla("a conversazione aperta ascolta solo l'orecchio che ce l'ha",
          "if fase_ora == SVEGLIA && !e_il_padrone(&chi) {" in ciclo
          and "Some(_) if !rivendica(&chi) => {" in ciclo
          and ciclo.index("Some(_) if !rivendica(&chi) => {") < ciclo.index("match dal_vivo(&bus, &orecchio,"))
controlla("spento il risveglio, non ascolta nemmeno l'orecchio lontano",
          re.search(r"if !del_pc\s*&& \(s\.fermato\.load\(Ordering::SeqCst\)\s*"
                    r"\|\| !crate::caps_voce::risveglio_richiesto\(\)", ciclo) is not None
          and "s.fermato.store(true, Ordering::SeqCst);" in RISVEGLIO_RS)
controlla("dal tablet parte anche la conversazione dal vivo",
          re.search(r"Orecchio::Lontano\(o\) => crate::live::Microfono::Lontano \{\s*pezzi: o\.dal_vivo\(\),",
                    RISVEGLIO_RS) is not None)

print("\n16. il programma col microfono si carica (D456)")
# Il 28 novembre l'APK del D455 si costruiva, si installava, e all'avvio non
# si caricava: Oboe e' C++, e la libreria del C++ non era collegata. Sul
# tablet che e' solo NOVA vuol dire nessuna schermata.
COSTRUZIONE = (TABLET / "build.rs").read_text(encoding="utf-8")
android = re.search(r'if std::env::var\("CARGO_CFG_TARGET_OS"\)\.as_deref\(\) == Ok\("android"\) \{(.*?)\n    \}',
                    COSTRUZIONE, re.S)
controlla("su Android la libreria del C++ si collega, statica e in fondo alla riga",
          android is not None
          and 'println!("cargo:rustc-link-arg=-lc++_static");' in android.group(1)
          and 'println!("cargo:rustc-link-arg=-lc++abi");' in android.group(1)
          and "tauri_build::build()" in COSTRUZIONE)
CONTROLLA = (TABLET / "controlla_apk.sh").read_text(encoding="utf-8")
controlla("c'e' il controllo da fare prima di installare, e gira dove gira l'NDK",
          "\r" not in CONTROLLA and CONTROLLA.startswith("#!/bin/sh\n")
          and "--undefined-only" in CONTROLLA and "--defined-only" in CONTROLLA
          and '[ "$guai" -eq 0 ] || exit 1' in CONTROLLA)
controlla("guarda i simboli che servono davvero, non quelli deboli",
          "awk '$1 == \"U\" {print $2}'" in CONTROLLA)
controlla("e la versione minima di Android la legge dal progetto",
          "minSdk" in CONTROLLA and re.search(r"minSdk\s*=\s*\d+",
                                              (ANDROID / "app" / "build.gradle.kts").read_text(encoding="utf-8")))
if sh is None:
    print("  [--] senza sh la sintassi del controllo non si prova qui")
else:
    r = subprocess.run([sh, "-n", str(TABLET / "controlla_apk.sh")], capture_output=True, text=True, timeout=30)
    controlla("il controllo si legge senza errori di sintassi", r.returncode == 0, r.stderr[-300:])
    r = subprocess.run([sh, str(TABLET / "controlla_apk.sh")], capture_output=True, text=True, timeout=30)
    controlla("senza un APK dice come si usa, e non dice che va bene",
              r.returncode == 2 and "uso: sh controlla_apk.sh" in r.stderr, r.stderr[-200:])
for nome in ("README.md", "README.en.md"):
    controlla(f"  {nome} lo dice a chi costruisce",
              "core/tablet/controlla_apk.sh" in (RADICE / nome).read_text(encoding="utf-8"))

print("\n17. la bocca: la voce di NOVA esce dal tablet (D457)")
# Il 28 novembre Gio, provato l'orecchio: «credo ascolti, ma l'audio non si
# sente». La risposta usciva dal PC. Adesso esce dal dispositivo che ha la
# conversazione.
VOCE_RS = (TABLET / "src" / "voce.rs").read_text(encoding="utf-8")
LIB = (TABLET / "src" / "lib.rs").read_text(encoding="utf-8")
VOCE_PORTALE = (CRATES / "nova-portale" / "src" / "voce.rs").read_text(encoding="utf-8")
SERVER_RS = (CRATES / "nova-core" / "src" / "server.rs").read_text(encoding="utf-8")
BOCCHE_RS = (CRATES / "nova-core" / "src" / "bocche.rs").read_text(encoding="utf-8")
CAPS_VOCE = (CRATES / "nova-core" / "src" / "caps_voce.rs").read_text(encoding="utf-8")
RISVEGLIO_RS = (CRATES / "nova-core" / "src" / "risveglio.rs").read_text(encoding="utf-8")
LIVE_RS = (CRATES / "nova-core" / "src" / "live.rs").read_text(encoding="utf-8")
controlla("la voce verso il dispositivo ha i suoi due argomenti e la sua frequenza",
          'pub const ARGOMENTO_SUONA: &str = "voce.suona";' in VOCE_PORTALE
          and 'pub const ARGOMENTO_ZITTA: &str = "voce.zitta";' in VOCE_PORTALE
          and "pub const FREQUENZA_DELLA_VOCE: u32 = 24_000;" in VOCE_PORTALE)
controlla("viaggia come un evento scritto solo sul filo del dispositivo, non sul bus",
          'Response::notification("event", json!({ "topic": argomento, "data": dati }))' in BOCCHE_RS
          and "bus.emit" not in BOCCHE_RS and "ARGOMENTO_SUONA" not in CAPS_VOCE + SERVER_RS + RISVEGLIO_RS)
ciclo_filo = LIB[LIB.index("async fn tieni_il_filo("):LIB.index("/// Com'e' il filo col PC, per la pagina che si apre.")]
controlla("il programma suona la voce che arriva e tace quando gli si dice, senza passarla alla pagina",
          re.search(r"ARGOMENTO_SUONA => \{.*?a\.suona\(&evento\.dati\);.*?ARGOMENTO_ZITTA => \{.*?a\.zitta\(\);"
                    r".*?_ => t\.gira\(&app, &evento\.topic, &evento\.dati\),", ciclo_filo, re.S) is not None)
controlla("l'altoparlante si apre alla prima voce e si chiude col filo",
          "let mut altoparlante: Option<voce::Altoparlante> = None;" in ciclo_filo
          and "tokio::task::spawn_blocking(voce::altoparlante)" in ciclo_filo
          and "drop(altoparlante);" in ciclo_filo)
controlla("la voce si porta alla frequenza dell'altoparlante, e zitto butta la coda",
          "Ricampiona::nuovo(FREQUENZA_DELLA_VOCE, frequenza)" in VOCE_RS
          and "self.coda.lock().unwrap().clear();" in VOCE_RS
          and "pop_front().unwrap_or(0.0)" in VOCE_RS)
controlla("sul PC la bocca nasce con l'orecchio, sullo stesso filo, e lo lascia prima che si chiuda",
          "bocca = Some(crate::bocche::apri(&o.id, &o.nome, tx.clone()));" in SERVER_RS
          and SERVER_RS.index("crate::bocche::chiudi(b);") < SERVER_RS.index("let _ = scrittura.await;"))
controlla("chi parla al tablet dal vivo sente la risposta dal tablet",
          re.search(r"Orecchio::Lontano\(o\) => crate::live::Microfono::Lontano \{\s*pezzi: o\.dal_vivo\(\),\s*"
                    r"bocca: crate::bocche::di\(&o\.id\)", RISVEGLIO_RS) is not None
          and re.search(r"Microfono::Lontano \{\s*bocca: Some\(lontana\),\s*\.\.\s*\} => lontana\.clone\(\),",
                        LIVE_RS) is not None)
controlla("e le frasi dette con la voce del PC escono da li' finche' la conversazione e' aperta",
          "let lontana = bocca_della_conversazione();" in CAPS_VOCE
          and "if crate::risveglio::fase() != crate::risveglio::SVEGLIA {" in CAPS_VOCE
          and CAPS_VOCE.count("dal_dispositivo(bocca, campioni).await") == 2)
controlla("se il tablet se ne va a meta', la frase esce dal PC",
          re.search(r"Err\(perche\) => \{.*?nova_voce::riproduci\(uscita_scelta\(\)\.as_deref\(\), &campioni, nova_voce::FREQUENZA\)",
                    CAPS_VOCE, re.S) is not None)
controlla("la prova dell'altoparlante la chiede il pannello: non e' una capacita'",
          '"portale/suona" => crate::portale::suona(' in SERVER_RS
          and "portale.suona" not in CAPS_VOCE)

print("\n18. mentre NOVA parla dal tablet il microfono del tablet non conta (D458)")
# Il 29 novembre, alla prima conversazione dal tablet: NOVA si sentiva dal
# microfono del tablet, si interrompeva e si rispondeva da sola. Nel
# pannello Gio ha «interrompibile» acceso, per le cuffie del PC.
LIVE_RS = (CRATES / "nova-core" / "src" / "live.rs").read_text(encoding="utf-8")
RISVEGLIO_RS = (CRATES / "nova-core" / "src" / "risveglio.rs").read_text(encoding="utf-8")
BOCCHE_RS = (CRATES / "nova-core" / "src" / "bocche.rs").read_text(encoding="utf-8")
controlla("da un dispositivo che non toglie l'eco la conversazione dal vivo non e' interrompibile, "
          "qualunque cosa dica il pannello",
          "nel_pannello && (!la_bocca_e_lontana || il_dispositivo_toglie_l_eco)" in LIVE_RS
          and "let la_bocca_e_lontana = matches!(&da, Microfono::Lontano { bocca: Some(_), .. });" in LIVE_RS
          and "interrompibile: si_puo_interrompere(s.interrompibile, la_bocca_e_lontana, senza_eco)," in LIVE_RS)
ciclo = RISVEGLIO_RS[RISVEGLIO_RS.index("async fn ciclo("):RISVEGLIO_RS.index("#[cfg(test)]")]
controlla("l'orecchio del dispositivo non ascolta finche' la sua bocca suona, e butta quello che ha sentito",
          "if s.bocca_aperta.load(Ordering::SeqCst) || orecchio.la_sua_bocca_parla() {" in ciclo
          and re.search(r"\|\| s\.bocca_aperta\.load\(Ordering::SeqCst\)\s*\|\| orecchio\.la_sua_bocca_parla\(\)",
                        ciclo) is not None
          and "crate::bocche::di(&o.id).is_some_and(|b| b.in_coda_ms() > 0)" in RISVEGLIO_RS)
controlla("col margine misurato sul tablet: mezzo secondo dopo l'ultima parola",
          "pub const RITARDO_DEL_FILO: Duration = Duration::from_millis(500);" in BOCCHE_RS)

print("\n19. il tablet toglie da se' l'eco, e allora a NOVA si parla sopra (D460)")
# Il 29 novembre Gio ha fatto notare che Gemini sul telefono, a volume alto,
# non si sente da solo, e che Alexa mentre parla non si risponde: aprono
# microfono e altoparlante come una chiamata, e il sistema toglie l'eco.
AUDIO_RS = (TABLET / "src" / "audio.rs").read_text(encoding="utf-8")
android, altrove = AUDIO_RS.split('#[cfg(not(target_os = "android"))]')
android = android[android.index('#[cfg(target_os = "android")]'):]
altrove = altrove[:altrove.index("pub use sistema::{Flusso, TOGLIE_L_ECO};")]
controlla("su Android il microfono si apre come in una chiamata: e' la sorgente a cui il sistema toglie l'eco",
          ".set_input_preset(InputPreset::VoiceCommunication)" in android
          and "pub const TOGLIE_L_ECO: bool = true;" in android)
controlla("e l'altoparlante suona come la voce di una chiamata: e' quella che il sistema sa di dover togliere",
          ".set_usage(Usage::VoiceCommunication)" in android
          and ".set_content_type(ContentType::Speech)" in android)
controlla("nessuno dei due sulla via veloce, dove il sistema salta gli effetti",
          android.count(".set_performance_mode(PerformanceMode::None)") == 2
          and "LowLatency" not in AUDIO_RS)
controlla("altrove si aprono com'erano, e non si dice di togliere un'eco che non si toglie",
          "pub const TOGLIE_L_ECO: bool = false;" in altrove
          and "default_input_device()" in altrove and "default_output_device()" in altrove
          and "VoiceCommunication" not in altrove)
dipendenze = {nome: corpo for nome, corpo in re.findall(r"^\[(target\.[^\n]+)\]\n((?:[^\[\n][^\n]*\n)+)", CARGO, re.M)}
controlla("le due librerie sono ognuna per il suo sistema: Oboe solo su Android, cpal solo altrove",
          re.search(r'^oboe = "', dipendenze.get("target.'cfg(target_os = \"android\")'.dependencies", ""), re.M)
          is not None
          and re.search(r'^cpal = "',
                        dipendenze.get("target.'cfg(not(target_os = \"android\"))'.dependencies", ""), re.M)
          is not None
          and len(re.findall(r"^oboe = ", CARGO, re.M)) == 1 and len(re.findall(r"^cpal = ", CARGO, re.M)) == 1,
          str(sorted(dipendenze)))
controlla("il microfono e l'altoparlante del programma passano tutti e due da li'",
          VOCE_RS.count("audio::ingresso(") == 1 and VOCE_RS.count("audio::uscita(") == 1
          and "cpal" not in VOCE_RS and "oboe" not in VOCE_RS and "mod audio;" in LIB)
controlla("l'audio del tablet e' in modo «comunicazione», con la voce sull'altoparlante e non sull'auricolare",
          '<uses-permission android:name="android.permission.MODIFY_AUDIO_SETTINGS" />' in MANIFESTO
          and "audio.mode = AudioManager.MODE_IN_COMMUNICATION" in FINESTRA
          and "it.type == AudioDeviceInfo.TYPE_BUILTIN_SPEAKER" in FINESTRA
          and "audio.setCommunicationDevice(it)" in FINESTRA and "audio.isSpeakerphoneOn = true" in FINESTRA)
controlla("lo mette all'apertura, e di nuovo ogni volta che torna in primo piano",
          "audioDaVivavoce()" in FINESTRA.split("override fun onCreate")[1].split("override fun")[0]
          and "audioDaVivavoce()"
          in FINESTRA.split("override fun onWindowFocusChanged")[1].split("private fun")[0]
          and FINESTRA.count("audioDaVivavoce()") == 3)
controlla("che toglie l'eco il dispositivo lo dice in ogni pezzo, e solo se lo fa",
          'pub const CAMPO_DELL_ECO: &str = "eco_tolta";' in VOCE_PORTALE
          and "params.get(CAMPO_DELL_ECO).and_then(Value::as_bool) == Some(true)" in VOCE_PORTALE
          and re.search(r"let da_mandare = if audio::TOGLIE_L_ECO \{\s*pezzo_senza_eco\(&p\)\s*\} else \{"
                        r"\s*pezzo\(&p\)\s*\};", VOCE_RS) is not None)
controlla("il PC lo legge da ogni pezzo e lo ricorda sull'orecchio: vale l'ultimo",
          "let senza_eco = nova_portale::voce::toglie_l_eco(pezzo);" in ospite
          and "orecchio.senza_eco.store(toglie_l_eco, Ordering::Relaxed);" in ORECCHI_RS
          and "pub fn toglie_l_eco(&self) -> bool {" in ORECCHI_RS)
controlla("la conversazione dal vivo lo sa dall'orecchio che l'ha svegliata, e lo scrive nel registro",
          "senza_eco: o.toglie_l_eco()," in RISVEGLIO_RS
          and "eco_tolta = senza_eco," in LIVE_RS)
controlla("l'orecchio del risveglio resta chiuso finche' la bocca suona, anche se il dispositivo toglie l'eco",
          "toglie_l_eco" not in ciclo
          and "toglie_l_eco" not in RISVEGLIO_RS[RISVEGLIO_RS.index("fn la_sua_bocca_parla("):
                                                 RISVEGLIO_RS.index("/// Il ciclo di questo orecchio deve andare avanti?")])
# Il sistema deve prima imparare la stanza: misurato sul Tab A8 il 30
# novembre, i primi dieci secondi di voce dopo ogni apertura del microfono
# tornano a 0,08 (senza niente 0,25), poi a 0,0001. Quindi non ci si fida
# della parola del dispositivo: a ogni conversazione si guarda.
passa = LIVE_RS[LIVE_RS.index("async fn passa_i_pezzi("):LIVE_RS.index("/// La conversazione col microfono e l'altoparlante veri")]
controlla("a ogni conversazione una guardia guarda se la voce di NOVA torna davvero dal microfono",
          "pub struct GuardiaDellEco {" in LIVE_RS
          and "pub const SOGLIA_DELL_ECO: f32 = 0.01;" in LIVE_RS
          and "pub const PEZZI_DELLA_PROVA: u32 = 20;" in LIVE_RS
          and re.search(r"let guardia: Option<Guardia> = \(s\.interrompibile && la_bocca_e_lontana\)\s*"
                        r"\.then\(\|\| Arc::new\(std::sync::Mutex::new\(GuardiaDellEco::nuova\(\)\)\)\);",
                        LIVE_RS) is not None)
controlla("finche' non e' provata il microfono tace mentre NOVA parla, come da un dispositivo che non la toglie",
          "nova_live::manda_il_microfono(false, parla, self.tace_da_ms)" in LIVE_RS
          and "self.provata = self.puliti_di_fila >= PEZZI_DELLA_PROVA;" in LIVE_RS)
controlla("provata, mentre NOVA parla passa solo quello che supera la soglia",
          "let passa = !parla || forza >= SOGLIA_DELL_ECO;" in LIVE_RS)
controlla("la guardia vede il pezzo com'e' arrivato, e quello che ferma diventa silenzio prima del guadagno",
          "if !g.guarda(forza(&pezzo), bocca.in_coda_ms() > 0) {" in passa
          and passa.index("pezzo.fill(0.0);") < passa.index("ingresso.passa(pezzo, nova_live::guadagno)")
          and "Aperto::Lontano(tokio::spawn(passa_i_pezzi(" in LIVE_RS)
controlla("e alla fine lascia il suo conto nel registro, senza le parole",
          '"dal vivo: la guardia dell\'eco"' in LIVE_RS
          and '"dal vivo: l\'eco e\' tolta, a NOVA si puo\' parlare sopra"' in LIVE_RS)
# Il 30 novembre, riaperto dopo una caduta del filo, il microfono e' durato
# tre decimi di secondo: Android chiude il flusso quando il suono cambia
# strada, e il programma lo credeva aperto.
controlla("se il sistema chiude un flusso da sotto, chi lo ha aperto viene avvisato",
          "pub type Caduto = Box<dyn FnMut() + Send>;" in AUDIO_RS
          and android.count("fn on_error_after_close(") == 2 and android.count("(self.caduto)();") == 2
          and "matches!(errore, cpal::StreamError::DeviceNotAvailable)" in altrove)
controlla("e il filo che lo teneva lo riapre, il microfono come l'altoparlante",
          "pub fn tieni_aperto<T>(" in VOCE_PORTALE
          and "pub const PRIMA_DI_RIAPRIRE: Duration = Duration::from_millis(300);" in VOCE_PORTALE
          and "tieni_aperto(primo, &ferma_filo, &caduto, || apri().ok());" in VOCE_RS
          and re.search(r"tieni_aperto\(primo, &ferma_filo, &caduto, \|\| \{\s*"
                        r"let \(f, frequenza\) = apri\(\)\.ok\(\)\?;", VOCE_RS) is not None
          and VOCE_RS.count("Box::new(move || caduto.store(true, Ordering::SeqCst)),") == 2)
controlla("un altoparlante riaperto a un'altra frequenza suona alla sua",
          "if ricampiona.0 != frequenza {" in VOCE_RS
          and "frequenza_filo.store(frequenza, Ordering::SeqCst);" in VOCE_RS)
PORTALE_RS = (CRATES / "nova-core" / "src" / "portale.rs").read_text(encoding="utf-8")
controlla("il pannello sa quali dispositivi tolgono l'eco",
          '"eco_tolta": orecchio.is_some_and(|o| o.toglie_l_eco()),' in PORTALE_RS)
controlla("e la prova dell'altoparlante ha un parlato finto, per misurare quanto ne torna dal microfono",
          "pub fn suono_di_prova(parlato: bool, secondi: f64) -> Vec<f32> {" in PORTALE_RS
          and 'Some("parlato") => true,' in PORTALE_RS and "const SILLABA_S: f64 = 0.25;" in PORTALE_RS)

print("\n20. una stanza che tace non e' un microfono muto, e un errore di NOVA si dice com'e' (D461)")
# Il primo dicembre, prima conversazione di Gio col tablet che toglie l'eco:
# nella stanza silenziosa il suo orecchio veniva preso per muto e per cinque
# secondi non ascoltava; e a ogni errore del cervello la voce si inventava
# un lavoro di riparazione, mentre il registro non diceva quale errore.
RISVEGLIO_RS = (CRATES / "nova-core" / "src" / "risveglio.rs").read_text(encoding="utf-8")
LIVE_RS = (CRATES / "nova-core" / "src" / "live.rs").read_text(encoding="utf-8")
NOVA_LIVE = (CRATES / "nova-live" / "src" / "lib.rs").read_text(encoding="utf-8")
ciclo = RISVEGLIO_RS[RISVEGLIO_RS.index("async fn ciclo("):RISVEGLIO_RS.index("#[cfg(test)]")]
controlla("un dispositivo che ha consegnato solo silenzio si riascolta subito, senza la pausa del microfono muto",
          "del_pc.then_some(std::time::Duration::from_secs(5))" in RISVEGLIO_RS
          # Cosa si fa dopo un ascolto andato male lo decide una funzione sola
          # (D465): senza pausa si riascolta, e nel ciclo quel ramo non dorme.
          and re.search(r"match pausa_del_microfono_muto\(del_pc\) \{\s*"
                        r"Some\(pausa\) => Dopo::Aspetta\(Fermo::Muto, pausa\),\s*"
                        r"None => Dopo::Riascolta,", RISVEGLIO_RS) is not None
          and re.search(r"Dopo::Riascolta => \{\s*tracing::debug!\([^;]*\);\s*\}", ciclo) is not None
          and "tokio::time::sleep(pausa).await;" in ciclo
          and "from_secs(5)" not in ciclo)
controlla("perche' NOVA non ha risposto resta nel registro: la prima riga dell'errore, accorciata",
          'motivo = %motivo_per_il_registro(&e),' in LIVE_RS
          and "\"dal vivo: NOVA non ci e' riuscita\"" in LIVE_RS
          and "const CARATTERI_DEL_MOTIVO: usize = 200;" in LIVE_RS)
controlla("e la voce ha l'ordine di riferire l'errore, non di inventarsi una riparazione",
          "Se \\\n         NOVA risponde con un errore" in NOVA_LIVE
          and "Non dire che stai sistemando, verificando o \\\n         riprovando qualcosa" in NOVA_LIVE)

print(f"\n{passati} passati, {len(falliti)} falliti")
for x in falliti:
    print("  FALLITO:", x)
sys.exit(1 if falliti else 0)
