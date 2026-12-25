#!/usr/bin/env python3
"""Builds the website (site/) in English and Norwegian:  python3 web/build.py

Every page is written twice, once per language, from the same pieces, so the two never drift apart.
Edit here, not in site/*.html.  The pictures come from web/draw.py; those of the app are real.

NOT LIVE YET: the download buttons go to github.com/mmichelli/ravn/releases/latest, and "Source" to the
repository.  Both start working with the first release, and the site should not be published before it.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "site")
SITE = "https://ravn.michelli.no"
SOURCE = "https://github.com/mmichelli/ravn"
RELEASES = SOURCE + "/releases/latest"
V = "1"  # bump when style.css or a picture changes, so browsers fetch them again

SLUG = {"en": {"home": "", "guide": "guide/", "private": "privacy/", "download": "download/"},
        "nb": {"home": "no/", "guide": "no/veiledning/", "private": "no/personvern/", "download": "no/last-ned/"}}
NAV = {"en": [("guide", "Guide"), ("private", "Privacy")], "nb": [("guide", "Veiledning"), ("private", "Personvern")]}
# Title and description.  Each title starts with what the visitor is looking for.
META = {
    "en": {
        "home": ("Ravn: correct a long transcript while you listen", "Ravn writes a first draft of your recording on your own computer. Then you correct the text while the sound plays, from the keyboard. For interviews, oral history and other long recordings."),
        "guide": ("How to correct a transcript in Ravn: guide and keys", "From a recording to a text you can vouch for: listening and correcting, names and speakers, every key, and the export for Word, NVivo, MAXQDA, ATLAS.ti and subtitles."),
        "private": ("What leaves your computer when you use Ravn", "The recording and the text stay on your computer. Ravn only goes online to download its speech models, and asks first. Where everything is kept, and how to delete it."),
        "download": ("Download Ravn for Linux, Mac and Windows", "Where to get Ravn, how to start, and how much it downloads for the language you need."),
    },
    "nb": {
        "home": ("Ravn: rett en lang utskrift mens du lytter", "Ravn skriver et utkast av opptaket på din egen maskin. Så retter du teksten mens lyden går, rett fra tastaturet. For intervjuer, muntlig historie og andre lange opptak."),
        "guide": ("Slik retter du en utskrift i Ravn: veiledning og taster", "Fra opptak til en tekst du kan stå inne for: lytte og rette, navn og talere, alle tastene, og eksport til Word, NVivo, MAXQDA, ATLAS.ti og undertekster."),
        "private": ("Hva som forlater maskinen når du bruker Ravn", "Opptaket og teksten blir på maskinen din. Ravn går bare på nett for å hente talemodellene, og spør først. Her står det hvor alt ligger, og hvordan du sletter det."),
        "download": ("Last ned Ravn for Linux, Mac og Windows", "Her får du tak i Ravn, og her står det hvordan du kommer i gang og hvor mye som lastes ned for språket du trenger."),
    },
}


def words(lang):
    return lambda en, nb: en if lang == "en" else nb


def url(lang, page):
    return "/" + SLUG[lang][page]


# ---- The pieces. -----------------------------------------------------------

def head(lang, title, about, extra=""):
    return f"""<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title}</title>
<meta name="description" content="{about}">
{extra}<meta name="theme-color" content="#F5F5F2" media="(prefers-color-scheme: light)">
<meta name="theme-color" content="#14121C" media="(prefers-color-scheme: dark)">
<link rel="icon" href="/img/ravn-mark.svg?v={V}" type="image/svg+xml">
<link rel="apple-touch-icon" href="/img/apple-touch-icon.png?v={V}">
<link rel="preload" href="/fonts/space-grotesk-700.woff2" as="font" type="font/woff2" crossorigin>
<link rel="stylesheet" href="/style.css?v={V}">
</head>
"""


def shell(lang, page, body):
    t, other = words(lang), "nb" if lang == "en" else "en"
    title, about = META[lang][page]
    here = SITE + url(lang, page)

    def current(p):
        return ' aria-current="page"' if p == page else ""

    extra = f"""<link rel="canonical" href="{here}">
<link rel="alternate" hreflang="en" href="{SITE + url('en', page)}">
<link rel="alternate" hreflang="nb" href="{SITE + url('nb', page)}">
<link rel="alternate" hreflang="x-default" href="{SITE + url('en', page)}">
<meta property="og:type" content="website">
<meta property="og:site_name" content="Ravn">
<meta property="og:locale" content="{t('en_GB', 'nb_NO')}">
<meta property="og:title" content="{title}">
<meta property="og:description" content="{about}">
<meta property="og:url" content="{here}">
<meta property="og:image" content="{SITE}/img/share/{lang}.jpg?v={V}">
<meta property="og:image:width" content="1200">
<meta property="og:image:height" content="630">
<meta property="og:image:alt" content="{t('Ravn: correct the text while you listen', 'Ravn: rett teksten mens du lytter')}">
<meta name="twitter:card" content="summary_large_image">
"""
    pages = "".join(f'<a href="{url(lang, p)}"{current(p)}>{name}</a>' for p, name in NAV[lang])
    return head(lang, title, about, extra) + f"""<body>
<a class="skip" href="#main">{t('To the text', 'Til innholdet')}</a>
<header class="bar">
  <a class="brand" href="{url(lang, 'home')}"{current('home')}><img src="/img/ravn-mark.svg?v={V}" alt="" width="42" height="42"><span>Ravn</span></a>
  <nav aria-label="{t('Pages', 'Sider')}">
    {pages}
    <a class="lang-switch" href="{url(other, page)}" hreflang="{other}" lang="{other}"><img class="flag" src="/img/flag-{'no' if lang == 'en' else 'gb'}.svg" alt="" width="22" height="16">{t('Norsk', 'English')}</a>
    <a class="nav-get" href="{url(lang, 'download')}"{current('download')}>{t('Download', 'Last ned')}</a>
  </nav>
</header>

<main id="main">
{body.strip()}
</main>

<footer>
  <p class="motto">{t('Every word, once more.', 'Hvert ord, én gang til.')}</p>
  <p class="footer-links"><a href="{url(lang, 'guide')}">{t('Guide', 'Veiledning')}</a><a href="{url(lang, 'private')}">{t('Privacy', 'Personvern')}</a><a href="{url(lang, 'download')}">{t('Download', 'Last ned')}</a><a href="{SOURCE}">{t('Source', 'Kildekode')}</a><a href="https://elg.michelli.no/{t('', 'no/')}">{t('Elg, for meetings', 'Elg, for møter')}</a></p>
  <p class="fine">{t('Ravn is free and open source, under the MIT licence. This site has no cookies and no tracking.', 'Ravn er gratis og har åpen kildekode, med MIT-lisens. Nettstedet har ingen informasjonskapsler og ingen sporing.')}</p>
</footer>
</body>
</html>
"""


def scene(name, alt):
    src = f"/img/scene-{name}-%s.svg?v={V}"
    return f'<picture class="scene"><source srcset="{src % "evening"}" media="(prefers-color-scheme: dark)"><img src="{src % "day"}" alt="{alt}" width="1200" height="896"></picture>'


def shot(lang, name, alt, eager=False):
    """A real picture of the app, light or dark as the page is; on a phone, of a narrow window."""
    ending = "no" if lang == "nb" else lang
    dark, phone = "(prefers-color-scheme: dark)", "(max-width: 40rem)"
    high = 1520 if name == "play" else 1280

    def src(window, look):
        return f"/img/app/{window}-{ending}-{look}.webp?v={V}"

    loading = "" if eager else ' loading="lazy"'
    return (f'<figure class="shot"><picture><source srcset="{src(name + "-narrow", "dark")}" media="{phone} and {dark}" width="960" height="{high}">'
            f'<source srcset="{src(name + "-narrow", "light")}" media="{phone}" width="960" height="{high}">'
            f'<source srcset="{src(name, "dark")}" media="{dark}">'
            f'<img src="{src(name, "light")}" alt="{alt}" width="2080" height="1400"{loading}></picture></figure>')


def facts(items):
    return '<dl class="facts">' + "".join(f"<div><dt>{a}</dt><dd>{b}</dd></div>" for a, b in items) + "</dl>"


def rows(items):
    return '<ul class="rows">' + "".join(f"<li><h3>{a}</h3><p>{b}</p></li>" for a, b in items) + "</ul>"


def page_head(h1, lede, picture=""):
    text = f'<div><h1>{h1}</h1><p class="lede">{lede}</p></div>'
    return f'<section class="page-head{"" if picture else " plain"}">{text}{picture}</section>'


def more(lang, page, label, part=""):
    return f'<p class="more-link"><a href="{url(lang, page)}{part}">{label}</a></p>'


def closing(lang):
    t = words(lang)
    return f"""
<section class="get-it">
  <h2>{t("Try it on the recording you are dreading", "Prøv den på opptaket du gruer deg til")}</h2>
  <p><a class="button" href="{url(lang, 'download')}">{t("Download Ravn", "Last ned Ravn")}</a></p>
</section>"""


# ---- What the pictures of the app show, for those who cannot see them. ------

def alts(lang):
    t = words(lang)
    return {
        "play": t("Ravn with an interview open: times and names in the margin, the text beside them, and the word being said marked while the sound plays. Words the model was unsure of are underlined with dots.",
                  "Ravn med et intervju åpent: tid og navn i margen, teksten ved siden av, og ordet som blir sagt, markert mens lyden går."),
        "replace": t("Find and replace in Ravn: “Fennay” is found in three places and is about to become “Finnay” in all of them.", "Finn og erstatt i Ravn: «Grindøya» finnes tre steder og skal bli «Grinnøya» alle tre stedene."),
        "who": t("A click on “Speaker 2” in the margin asks who says this. One field gives the speaker a name everywhere.", "Et klikk på «Taler 2» i margen spør hvem som sier dette. Ett felt gir taleren navn overalt."),
        "export": t("The export asks where the text is going: Word, subtitles, NVivo, MAXQDA, ATLAS.ti, plain text or Markdown.", "Eksporten spør hvor teksten skal: Word, undertekster, NVivo, MAXQDA, ATLAS.ti, ren tekst eller Markdown."),
    }


# ---- The pages. ------------------------------------------------------------

def home(lang):
    t, alt = words(lang), alts(lang)
    return f"""<section class="hero">
  <div>
    <h1>{t("Correct the text while you listen.", "Rett teksten mens du lytter.")}</h1>
    <p class="lede">{t("You have a long recording, and what it says on paper has to be right. Ravn writes the first draft on your own computer. Then you play the sound and put right what it got wrong.",
                       "Du har et langt opptak, og det som står på papiret, må stemme. Ravn skriver utkastet på din egen maskin. Så spiller du av lyden og retter det som ble feil.")}</p>
    <p class="get"><a class="button" href="{url(lang, 'download')}">{t("Download Ravn", "Last ned Ravn")}</a><a href="{url(lang, 'guide')}">{t("See how it works", "Se hvordan det virker")}</a></p>
  </div>
  {scene("home", t("A raven with a pencil in its beak stands by a tape recorder on a rock. A long strip of paper runs out of the recorder, down the rock and over to a hare, who holds the other end.",
                   "En ravn med en blyant i nebbet står ved en båndopptaker på en stein. Ut av opptakeren går en lang papirremse, ned steinen og bort til en hare som holder i den andre enden."))}
</section>

<section class="watch">
  <h2 class="quote">{t("“An hour and a quarter of interview, and I have to vouch for every word.”", "«Over en time med intervju, og jeg må stå inne for hvert ord.»")}</h2>
  {shot(lang, "play", alt["play"])}
  <p class="fine caption">{t("This is the app. The interview is made up.", "Slik ser appen ut. Intervjuet er oppdiktet.")}</p>
</section>

<section class="split">
  <h2>{t("Your hands stay on the keyboard", "Hendene blir på tastaturet")}</h2>
  {facts([
    (t("The sound shows you the place", "Lyden viser deg stedet"), t("The word being said is marked. Hold <kbd>Ctrl</kbd> and click any word to hear it from there.", "Ordet som blir sagt, er markert. Hold <kbd>Ctrl</kbd> og klikk på et ord for å høre det derfra.")),
    (t("Typing doesn't stop it", "Lyden går mens du skriver"), t("Correct a word and the sound carries on. The text stays where you are typing.", "Rett et ord, og lyden fortsetter. Teksten blir stående der du skriver.")),
    (t("Tab stops, and steps back", "Tab stopper og går litt tilbake"), t("Press it again and you hear the last second and a half once more, so you find the thread at once.", "Trykk en gang til, så får du det siste halvannet sekundet om igjen og finner tråden med en gang.")),
    (t("You see how far you have come", "Du ser hvor langt du er kommet"), t("Mark the text as checked as you go. Close Ravn, and next time it opens where you were.", "Merk teksten som rettet etter hvert. Lukk Ravn, og neste gang åpner den der du var.")),
  ])}
</section>

<section class="band night">
  <div class="inside">
    <h2>{t("Hour three types like minute one.", "Du skriver like lett i tredje time.")}</h2>
    <dl class="numbers">
      <div><dt>{t("to open ten hours of transcript", "for å åpne ti timer med utskrift")}</dt><dd>{t("About 0.1 s", "Rundt 0,1 s")}</dd></div>
      <div><dt>{t("from key to screen, for 95 of 100 key presses", "fra tast til skjerm, for 95 av 100 tastetrykk")}</dt><dd>{t("26 ms at most", "Høyst 26 ms")}</dd></div>
    </dl>
    <p class="fine">{t("Measured in the Linux app.", "Målt i Linux-appen.")}</p>
  </div>
</section>

<section class="entry">
  <div>
    <h2>{t("The same name is wrong all the way through.", "Det samme navnet er feil hele veien.")}</h2>
    <p>{t("Correct it everywhere at once, or look at each place first. The words around it keep their times, and one <kbd>Ctrl</kbd>+<kbd>Z</kbd> takes it all back.", "Rett det overalt på én gang, eller se på hvert sted først. Ordene rundt beholder tidene sine, og én <kbd>Ctrl</kbd>+<kbd>Z</kbd> angrer alt.")}</p>
    {more(lang, "guide", t("Names and speakers", "Navn og talere"), "#names")}
  </div>
  {shot(lang, "replace", alt["replace"])}
</section>

<section class="band lichen">
  <div class="inside entry flip">
    <div>
      <h2>{t("I promised them it would stay with me.", "Jeg har lovet at det blir hos meg.")}</h2>
      <p>{t("Nothing is uploaded, neither sound nor text. Ravn only goes online to download its speech models, and it asks you first.", "Ingenting lastes opp, verken lyd eller tekst. Ravn går bare på nett for å hente talemodellene, og spør deg først.")}</p>
      {more(lang, "private", t("What leaves the computer", "Hva som forlater maskinen"))}
    </div>
    {scene("private", private_alt(lang))}
  </div>
</section>

<section class="entry">
  <div>
    <h2>{t("Then the real work starts, in another program.", "Så begynner det egentlige arbeidet, i et annet program.")}</h2>
    <p>{t("Say where the text is going. Ravn puts names and times where that program's own instructions ask for them.", "Si hvor teksten skal. Ravn setter navn og tider der programmets egen veiledning vil ha dem.")}</p>
    {more(lang, "guide", t("Every export", "Alle eksportene"), "#export")}
  </div>
  {shot(lang, "export", alt["export"])}
</section>
""" + closing(lang)


def private_alt(lang):
    return words(lang)("A raven on the turf roof of a locked storehouse, with the key in its beak. A fox sits below and looks up.", "En ravn på torvtaket til et låst stabbur, med nøkkelen i nebbet. En rev sitter nedenfor og ser opp.")


def guide(lang):
    t, alt = words(lang), alts(lang)

    def part(name, title, items, picture=""):
        does = "".join(f"<div><h3>{a}</h3><p>{b}</p></div>" for a, b in items)
        return f'<section class="step{"" if picture else " wordy"}" id="{name}"><h2>{title}</h2><div class="does">{does}</div>{picture}</section>'

    k = lambda *names: "+".join(f"<kbd>{n}</kbd>" for n in names)
    enter, back = "Enter", t("Backspace", "Rettetasten")
    keys = [
        (t("Play and stop", "Spill av og stopp"), k("Tab") + t(" or ", " eller ") + k("Ctrl", t("Space", "Mellomrom"))),
        (t("Play from the cursor", "Spill av fra markøren"), k("Ctrl", "J")),
        (t("Play from a word", "Spill av fra et ord"), k("Ctrl") + t(" and click", " og klikk")),
        (t("Five seconds back, or on", "Fem sekunder tilbake eller fram"), k("Alt", "←") + " " + k("Alt", "→")),
        (t("Slower, or faster", "Saktere eller fortere"), k("Alt", "−") + " " + k("Alt", "+")),
        (t("The turn before, or after", "Forrige eller neste replikk"), k("Ctrl", "↑") + " " + k("Ctrl", "↓")),
        (t("Give this to speaker 1&nbsp;to&nbsp;9", "Gi dette til taler 1&nbsp;til&nbsp;9"), k("Ctrl", "1") + " … " + k("Ctrl", "9")),
        (t("Split a turn, or join two", "Del en replikk, eller slå sammen to"), k(enter) + " " + k(back)),
        (t("The next doubtful word", "Neste usikre ord"), k("F8")),
        (t("Checked to here", "Rettet hit"), k("Ctrl", enter)),
        (t("Find", "Finn"), k("Ctrl", "F")),
        (t("Find and replace", "Finn og erstatt"), k("Ctrl", "H")),
        (t("Undo, or redo", "Angre eller gjør&nbsp;om"), k("Ctrl", "Z") + " " + k("Ctrl", "Shift", "Z")),
        (t("Copy with name and time", "Kopier med navn og tid"), k("Ctrl", "Shift", "C")),
        (t("Export", "Eksporter"), k("Ctrl", "E")),
    ]
    exports = [
        ("Word", ".docx", t("Name and time above each turn.", "Navn og tid over hver replikk.")),
        (t("NVivo on Windows", "NVivo på Windows"), ".docx", t("A table with time, speaker and text.", "En tabell med tid, navn og tekst.")),
        (t("NVivo on Mac", "NVivo på Mac"), ".txt", t("Plain text, with the name and a colon before what is said.", "Ren tekst, med navn og kolon foran det som blir sagt.")),
        ("MAXQDA", ".docx", t("The time after each turn.", "Tiden etter hver replikk.")),
        ("ATLAS.ti", ".vtt", t("Whole turns, with names and times.", "Hele replikker, med navn og tid.")),
        (t("Subtitles", "Undertekster"), ".srt", t("At most two lines at a time, for video players and editors.", "Høyst to linjer om gangen, for videoavspillere og videoredigering.")),
        (t("Subtitles for the web", "Undertekster for nettet"), ".vtt", t("The same, with the speakers' names in it.", "Det samme, med navnene på dem som snakker.")),
        (t("Plain text", "Ren tekst"), ".txt", t("Names, times and text.", "Navn, tid og tekst.")),
        ("Markdown", ".md", t("For Obsidian and other notes.", "For Obsidian og andre notater.")),
    ]
    return page_head(t("From recording to a text you can vouch for", "Fra opptak til en tekst du kan stå inne for"),
                     t("The draft is the computer's job. This is about yours: listening, correcting, and handing the text on.", "Utkastet tar maskinen seg av. Dette handler om din del: å lytte, rette og levere teksten videre.")) + f"""
{part("start", t("Open a recording", "Åpne et opptak"), [
    (t("Drop it on the window", "Slipp det på vinduet"), t("Sound or video: MP3, M4A, WAV, FLAC, MP4, MOV and more. If you have subtitles already, open the SRT or VTT file instead.", "Lyd eller video: MP3, M4A, WAV, FLAC, MP4, MOV og flere. Har du undertekster fra før, åpner du SRT- eller VTT-filen i stedet.")),
    (t("Say what is spoken", "Si hva som snakkes"), t("Norwegian, English, both, or another European language. If you know how many people are speaking, say that too.", "Norsk, engelsk, begge deler eller et annet europeisk språk. Vet du hvor mange som snakker, sier du det også.")),
    (t("Start before it is done", "Begynn før den er ferdig"), t("The text comes in from the beginning, and you can correct it while the rest is being written. Ravn never changes a word you have typed.", "Teksten kommer fra begynnelsen av, og du kan rette mens resten blir skrevet. Ravn endrer aldri et ord du har skrevet.")),
])}
{part("listen", t("Listen and correct", "Lytt og rett"), [
    (t("Play from any word", "Spill av fra et hvilket som helst ord"), t(f"Hold {k('Ctrl')} and click it. {k('Tab')} stops and starts, and steps a second and a half back when it stops.", f"Hold {k('Ctrl')} og klikk på det. {k('Tab')} stopper og starter, og går halvannet sekund tilbake når den stopper.")),
    (t("The text follows, until you type", "Teksten følger med til du skriver"), t("Then it stays with you while the sound goes on. <b>Back to the sound</b> takes you to the word being said.", "Da blir den hos deg mens lyden går videre. <b>Tilbake til lyden</b> tar deg til ordet som blir sagt.")),
    (t("A hard passage", "Et vanskelig sted"), t(f"Slow down to half speed with {k('Alt', '−')}, or go five seconds back with {k('Alt', '←')}. Through the easy parts you can go up to double.", f"Senk farten til det halve med {k('Alt', '−')}, eller gå fem sekunder tilbake med {k('Alt', '←')}. Der det går lett, kan du doble farten.")),
], shot(lang, "play", alt["play"], eager=True))}
{part("doubt", t("Words the model was unsure of", "Ord modellen var usikker på"), [
    (t("A dotted line", "En prikket strek"), t(f"In English and other European languages, words the model was unsure of have a dotted line under them. {k('F8')} goes to the next one.", f"På engelsk og andre europeiske språk får ord modellen var usikker på, en prikket strek under seg. {k('F8')} går til det neste.")),
    (t("Not in Norwegian", "Ikke på norsk"), t("The Norwegian model does not say which words it is unsure of, so nothing is marked there.", "Den norske modellen sier ikke fra om hvilke ord den er usikker på. I norsk tekst er derfor ingenting merket.")),
    (t("No line does not mean right", "Uten strek er ikke det samme som riktig"), t("The model can be wrong where it was sure. It can even write something nobody said. The only check is to listen.", "Modellen kan ta feil der den var sikker. Den kan til og med skrive noe ingen har sagt. Det eneste som hjelper, er å lytte.")),
])}
{part("names", t("Names and terms", "Navn og faguttrykk"), [
    (t("Once is enough", "Én gang er nok"), t(f"{k('Ctrl', 'H')} finds the name and changes it in every place, or one at a time. One {k('Ctrl', 'Z')} takes it back.", f"{k('Ctrl', 'H')} finner navnet og retter det alle steder, eller ett om gangen. Én {k('Ctrl', 'Z')} angrer.")),
    (t("Per, but not person", "Per, men ikke person"), t("<b>Whole words</b> leaves longer words with the same letters alone.", "<b>Hele ord</b> lar lengre ord med de samme bokstavene være i fred.")),
], shot(lang, "replace", alt["replace"]))}
{part("speakers", t("Who said it", "Hvem som sa det"), [
    (t("Give them names", "Gi dem navn"), t("Ravn tells the voices apart and numbers them. Click a number in the margin and write the name: it changes everywhere, and in every export.", "Ravn skiller stemmene og gir dem nummer. Klikk på nummeret i margen og skriv navnet, så endres det overalt og i alle eksporter.")),
    (t("When it cut in the wrong place", "Når den har delt på feil sted"), t(f"Press {k(enter)} where the other person starts, and {k('Ctrl', '2')} to give the rest to speaker 2.", f"Trykk {k(enter)} der den andre begynner, og {k('Ctrl', '2')} for å gi resten til taler 2.")),
    (t("Two speakers who are one", "To talere som er samme person"), t("Give both the same name, and they become one.", "Gi begge samme navn, så blir de til én.")),
], shot(lang, "who", alt["who"]))}
{part("later", t("Stop, and carry on another day", "Stopp, og fortsett en annen dag"), [
    (t("It saves by itself", "Den lagrer av seg selv"), t("The text is in a file of its own beside the recording. The recording is never changed.", "Teksten ligger i en egen fil ved siden av opptaket. Selve opptaket blir aldri endret.")),
    (t("Checked to here", "Rettet hit"), t(f"{k('Ctrl', enter)} marks everything above the cursor as checked, with a line in the margin.", f"{k('Ctrl', enter)} merker alt over markøren som rettet, med en strek i margen.")),
    (t("Yesterday's version", "Gårsdagens versjon"), t("<b>Earlier versions</b> in the menu has one for every hour you worked, up to forty. It opens as a file of its own, and today's text stays as it is.", "<b>Tidligere versjoner</b> i menyen har én for hver time du har arbeidet, opptil førti. Den åpnes som en egen fil, og dagens tekst blir som den er.")),
])}
<section class="step" id="export">
  <h2>{t("Hand it on", "Lever det videre")}</h2>
  <div class="does"><div><h3>{t("Say where it is going", "Si hvor teksten skal")}</h3><p>{t(f"{k('Ctrl', 'E')} asks which program the text is for, and lays it out for that one.", f"{k('Ctrl', 'E')} spør hvilket program teksten skal til, og setter den opp for det.")}</p></div>
  <div><h3>{t("Laid out for, not tested in", "Satt opp for, ikke prøvd i")}</h3><p>{t("The layouts for NVivo, MAXQDA and ATLAS.ti follow those programs' own instructions. We have not yet tried them in the programs themselves, so try a short file first.", "Oppsettene for NVivo, MAXQDA og ATLAS.ti følger veiledningene til programmene. Vi har ikke prøvd dem i selve programmene ennå, så prøv med en kort fil først.")}</p></div>
  <div><h3>{t("Just one quote", "Bare ett sitat")}</h3><p>{t(f"Select it and press {k('Ctrl', 'Shift', 'C')}. The name and the time come with it.", f"Marker det og trykk {k('Ctrl', 'Shift', 'C')}. Navnet og tiden blir med.")}</p></div></div>
  <ul class="exports">{"".join(f"<li><h3>{a}</h3><code>{b}</code><p>{c}</p></li>" for a, b, c in exports)}</ul>
</section>
<section class="step wordy" id="keys">
  <h2>{t("The keys", "Tastene")}</h2>
  <div><dl class="keys">{"".join(f"<div><dt>{a}</dt><dd>{b}</dd></div>" for a, b in keys)}</dl>
  <p class="fine">{t(f"These are the keys on Linux. {k('F1')} shows them in the app.", f"Dette er tastene på Linux. {k('F1')} viser dem i appen.")}</p></div>
</section>""" + closing(lang)


def private(lang):
    t = words(lang)
    return page_head(t("The recording stays with you", "Opptaket blir hos deg"),
                     t("Ravn works on your own computer. There is no account and no server that could receive your recording.", "Ravn arbeider på din egen maskin. Det finnes ingen konto, og ingen server som kan ta imot opptaket."), scene("private", private_alt(lang))) + f"""
<section class="split">
  <h2>{t("What leaves the computer", "Hva som forlater maskinen")}</h2>
  {rows([
    (t("The recording", "Opptaket"), t("Never sent. Ravn only reads it, and never changes it.", "Sendes aldri. Ravn bare leser det og endrer det aldri.")),
    (t("The text and the names", "Teksten og navnene"), t("Never sent.", "Sendes aldri.")),
    (t("The one thing it fetches", "Det eneste den henter"), t("The speech models come from GitHub and Hugging Face the first time you use a language. Ravn says how large the download is and waits for your answer. As with any download, those two see your IP address. They see nothing about the recording.", "Talemodellene hentes fra GitHub og Hugging Face første gang du bruker et språk. Ravn sier hvor stor nedlastingen er, og venter på svar. Som ved all nedlasting ser de to IP-adressen din. De får ikke vite noe om opptaket.")),
    (t("Reports and updates", "Rapporter og oppdateringer"), t("Ravn sends no crash reports or usage figures, and does not look for updates by itself.", "Ravn sender ingen feilrapporter eller brukstall, og ser ikke etter oppdateringer på egen hånd.")),
  ])}
</section>
<section class="split">
  <h2>{t("Where everything is", "Hvor alt ligger")}</h2>
  {rows([
    (t("Beside the recording", "Ved siden av opptaket"), t("The transcript, as a file that ends in <code>.ravn</code>. What you export goes where you choose.", "Utskriften, som en fil som slutter på <code>.ravn</code>. Det du eksporterer, havner der du velger.")),
    (t("Among Ravn's own files", "Blant Ravns egne filer"), t("Earlier versions of your transcripts, a list of the files you opened last, and the speech models. On Linux that is <code>~/.local/share/ravn</code>.", "Tidligere versjoner av utskriftene, en liste over filene du åpnet sist, og talemodellene. På Linux er det <code>~/.local/share/ravn</code>.")),
    (t("When the project ends", "Når prosjektet er slutt"), t("Delete the recording, the <code>.ravn</code> file, what you exported, and the folder <code>versions</code> among Ravn's own files. Remember your backups.", "Slett opptaket, <code>.ravn</code>-filen, det du har eksportert, og mappen <code>versions</code> blant Ravns egne filer. Husk sikkerhetskopiene.")),
  ])}
</section>
<section class="split">
  <h2>{t("Local is not the same as approved", "Lokalt er ikke det samme som godkjent")}</h2>
  <div class="prose">
    <p>{t("That nothing is sent answers one question. Your employer, university or ethics board may have others: whether the recording may be on this computer at all, whether the disk is encrypted, and what the people you recorded have agreed to.", "At ingenting sendes, svarer på ett spørsmål. Arbeidsgiveren, universitetet eller personvernombudet kan ha flere: om opptaket i det hele tatt får ligge på denne maskinen, om disken er kryptert, og hva de du har tatt opp, har samtykket til.")}</p>
    <p>{t("Ravn cannot answer those for you. Ask before you start.", "Det kan ikke Ravn svare på for deg. Spør før du begynner.")}</p>
  </div>
</section>
<section class="split">
  <h2>{t("This website", "Dette nettstedet")}</h2>
  <div class="prose"><p>{t("No cookies, no tracking, and nothing fetched from anywhere else. It is hosted on GitHub Pages, and GitHub sees the IP address of those who visit.", "Ingen informasjonskapsler, ingen sporing, og ingenting hentes fra andre steder. Det ligger på GitHub Pages, og GitHub ser IP-adressen til dem som besøker det.")}</p></div>
</section>""" + closing(lang)


def download(lang):
    t = words(lang)
    get = t("To the releases page", "Til nedlasting")
    platforms = "".join(f'<li><h2>{name}</h2><a class="button" href="{RELEASES}" aria-label="{name}: {get}">{get}</a></li>' for name in ("Linux", "Mac", "Windows"))
    return page_head(t("Download Ravn", "Last ned Ravn"), t("Every version is on the releases page on GitHub, for each system as soon as it is ready. If yours isn't there, it is still being made.", "Alle versjoner ligger på GitHub, for hvert system så snart de er klare. Finner du ikke ditt, er det fortsatt under arbeid.")) + f"""
<ul class="platforms">{platforms}</ul>
<section class="split">
  <h2>{t("The first time", "Den første gangen")}</h2>
  {facts([
    (t("Drop a recording on the window", "Slipp et opptak på vinduet"), t("Ravn asks what language is spoken in it.", "Ravn spør hvilket språk som snakkes.")),
    (t("Say yes to the speech models", "Si ja til talemodellene"), t("They are downloaded once for each language. After that Ravn needs no connection.", "De lastes ned én gang for hvert språk. Etter det trenger ikke Ravn nett.")),
    (t("Start correcting", "Begynn å rette"), t(f'The text comes in from the beginning, and you don\'t have to wait for all of it. The <a href="{url(lang, "guide")}">guide</a> has the keys.', f'Teksten kommer fra begynnelsen av, og du trenger ikke vente på alt. Tastene står i <a href="{url(lang, "guide")}">veiledningen</a>.')),
  ])}
</section>
<section class="split">
  <h2>{t("How much it downloads", "Hvor mye som lastes ned")}</h2>
  <div>{rows([
    (t("Norwegian", "Norsk"), t("About 410 MB. The model is NB-Whisper, from the National Library of Norway.", "Rundt 410 MB. Modellen er NB-Whisper, fra Nasjonalbiblioteket.")),
    (t("English and other European languages", "Engelsk og andre europeiske språk"), t("About 710 MB. The model is NVIDIA's Parakeet, for 25 languages.", "Rundt 710 MB. Modellen er Parakeet fra NVIDIA, for 25 språk.")),
    (t("Norwegian and English together", "Norsk og engelsk sammen"), t("About 1.2 GB.", "Rundt 1,2 GB.")),
  ])}
  <p class="fine after">{t('If you have <a href="https://elg.michelli.no/">Elg</a>, Ravn uses the models it already has.', 'Har du <a href="https://elg.michelli.no/no/">Elg</a>, bruker Ravn modellene som alt er der.')}</p></div>
</section>"""


PAGES = {"home": home, "guide": guide, "private": private, "download": download}


def missing():
    """GitHub Pages has one page for what is not there, so it speaks both languages."""
    return head("en", "Not here – Ravn", "This page does not exist.", '<meta name="robots" content="noindex">\n') + f"""<body>
<header class="bar"><a class="brand" href="/"><img src="/img/ravn-mark.svg?v={V}" alt="" width="42" height="42"><span>Ravn</span></a></header>
<main id="main"><section class="page-head">
  <div><h1>There is nothing here.</h1><p class="lede">The page has moved, or the address is wrong. <a href="/">To the front page</a></p>
  <p class="lede" lang="nb">Her er det ingenting. Siden er flyttet, eller adressen er feil. <a href="/no/">Til forsiden</a></p></div>
  {scene("private", private_alt("en"))}
</section></main>
</body>
</html>
"""


def write(path, text):
    path = os.path.join(ROOT, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


if __name__ == "__main__":
    for lang in SLUG:
        for page, make in PAGES.items():
            write(SLUG[lang][page] + "index.html", shell(lang, page, make(lang)))
    write("404.html", missing())
    write("CNAME", "ravn.michelli.no\n")
    write("robots.txt", f"User-agent: *\nAllow: /\nSitemap: {SITE}/sitemap.xml\n")
    links = lambda page: "".join(f'<xhtml:link rel="alternate" hreflang="{l}" href="{SITE + url(l, page)}"/>' for l in SLUG)
    write("sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n'
          + "".join(f"<url><loc>{SITE + url(lang, page)}</loc>{links(page)}</url>\n" for lang in SLUG for page in PAGES) + "</urlset>\n")
    print(f"{len(SLUG) * len(PAGES)} pages")
