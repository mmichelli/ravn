#!/usr/bin/env python3
"""Builds the website (site/) in English and Norwegian:  python3 web/build.py

Every page is written twice, once per language, from the same pieces, so the two never drift apart.
Edit here, not in site/*.html.  The pictures come from web/draw.py; those of the app are real.

NOT LIVE YET: the download button goes to github.com/mmichelli/ravn/releases/latest, and "Source" to the
repository.  Both start working with the first release, and the site should not be published before it.
"""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "site")
SITE = "https://ravn.michelli.no"
SOURCE = "https://github.com/mmichelli/ravn"
RELEASES = SOURCE + "/releases/latest"
V = "3"  # bump when style.css or a picture changes, so browsers fetch them again

SLUG = {"en": {"home": "", "guide": "guide/", "private": "privacy/", "download": "download/"},
        "nb": {"home": "no/", "guide": "no/veiledning/", "private": "no/personvern/", "download": "no/last-ned/"}}
NAV = {"en": [("guide", "Guide"), ("private", "Privacy")], "nb": [("guide", "Veiledning"), ("private", "Personvern")]}
# Title and description.  Each title starts with what the visitor is looking for.
META = {
    "en": {
        "home": ("Ravn: correct a long transcript while you listen", "Ravn writes a first draft of your recording on your own computer. Then you correct the text while the sound plays, from the keyboard. For interviews, oral history and other long recordings."),
        "guide": ("How to correct a transcript in Ravn: guide and keys", "From a recording to a text you can vouch for: listening and correcting, names and speakers, every key, and the export for Word, NVivo, MAXQDA, ATLAS.ti and subtitles."),
        "private": ("What leaves your computer when you use Ravn", "The recording and the text stay on your computer. Ravn only goes online to download its speech models, and asks first. Where everything is kept, and how to delete it."),
        "download": ("Download Ravn for Linux", "Where to get Ravn, how to install it on Linux, how to start, and how much it downloads for the language you need."),
    },
    "nb": {
        "home": ("Ravn: rett en lang utskrift mens du lytter", "Ravn skriver et utkast av opptaket på din egen maskin. Så retter du teksten mens lyden går, rett fra tastaturet. For intervjuer, muntlig historie og andre lange opptak."),
        "guide": ("Slik retter du en utskrift i Ravn: veiledning og taster", "Fra opptak til en tekst du kan stå inne for: lytte og rette, navn og talere, alle tastene, og eksport til Word, NVivo, MAXQDA, ATLAS.ti og undertekster."),
        "private": ("Hva som forlater maskinen når du bruker Ravn", "Opptaket og teksten blir på maskinen din. Ravn går bare på nett for å hente talemodellene, og spør først. Her står det hvor alt ligger, og hvordan du sletter det."),
        "download": ("Last ned Ravn for Linux", "Her får du tak i Ravn, og her står det hvordan du installerer den på Linux, kommer i gang, og hvor mye som lastes ned for språket du trenger."),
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

    def src(window, look):
        return f"/img/app/{window}-{ending}-{look}.webp?v={V}"

    loading = "" if eager else ' loading="lazy"'
    return (f'<figure class="shot"><picture><source srcset="{src(name + "-narrow", "dark")}" media="{phone} and {dark}" width="1260" height="1780">'
            f'<source srcset="{src(name + "-narrow", "light")}" media="{phone}" width="1260" height="1780">'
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
        "play": t("Ravn with an interview open: times and names in the margin, the text beside them, and the word being said marked while the sound plays. Words the model was unsure of are underlined.",
                  "Ravn med et intervju åpent: tid og navn i margen, teksten ved siden av, og ordet som blir sagt, markert mens lyden går."),
        "replace": t("Find and replace in Ravn: “Fennay” is found in two places and is about to become “Finnay”. Below the search it says that the text also has “Fenney”, once.", "Finn og erstatt i Ravn: «Grindøya» finnes to steder og skal bli «Grinnøya». Under søket står det at teksten også har «Grindøia», én gang."),
        "import": t("A transcript just brought into Ravn. It has names, but no times yet, and there is a button: Auto-sync.", "En utskrift som nettopp er hentet inn i Ravn. Den har navn, men ingen tider ennå, og en knapp: Synkroniser alt."),
        "film": t("An interview with a film: the text on one side, a drawn mail boat on the other, with the subtitle of what is being said on the picture.", "Et intervju med film: teksten på den ene siden, en tegnet postbåt på den andre, med underteksten til det som blir sagt, på bildet."),
        "timing": t("The buttons for the times: Sync, one second or a tenth earlier or later, and Auto-sync.", "Knappene for tidene: Synkroniser, ett sekund eller et tidels sekund fram eller tilbake, og Synkroniser alt."),
        "style": t("A transcript with one phrase in yellow, one in bold and a sentence in italics. The sentence is selected, and the buttons for styling are over the player.", "En utskrift med noen ord i gult, noen i fet skrift og en setning i kursiv. Setningen er markert, og knappene for formatering ligger over avspilleren."),
        "who": t("A click on “Ellen” in the margin shows the speakers, the name, and a switch: Remember this voice. It is off.", "Et klikk på «Ingrid» i margen viser talerne, navnet og en bryter: Husk denne stemmen. Den er av."),
        "palette": t("All commands: “subt” is typed, and below are the commands for subtitles, each with its key.", "Alle kommandoer: «undert» er skrevet, og under står kommandoene for undertekster, hver med sin tast."),
        "export": t("The export: Word, subtitles, NVivo, MAXQDA, ATLAS.ti, plain text or Markdown.", "Eksporten: Word, undertekster, NVivo, MAXQDA, ATLAS.ti, ren tekst eller Markdown."),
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
    (t("The sound shows you the place", "Lyden viser deg stedet"), t("The word being said is marked. <kbd>Ctrl</kbd>+<kbd>J</kbd> plays from the cursor, and a click on a sentence takes the recording there.", "Ordet som blir sagt, er markert. <kbd>Ctrl</kbd>+<kbd>J</kbd> spiller av fra markøren, og et klikk på en setning tar opptaket dit.")),
    (t("Typing doesn't stop it", "Lyden går mens du skriver"), t("Correct a word and the sound carries on. The text stays where you are typing.", "Rett et ord, og lyden fortsetter. Teksten blir stående der du skriver.")),
    (t("Tab stops, and steps back", "Tab stopper og går litt tilbake"), t("Press it again and you hear the last second and a half once more, so you find the thread at once.", "Trykk en gang til, så får du det siste halvannet sekundet om igjen og finner tråden med en gang.")),
    (t("You see how far you have come", "Du ser hvor langt du er kommet"), t("Mark the text as checked as you go. Close Ravn, and next time it opens where you were.", "Merk teksten som rettet etter hvert. Lukk Ravn, og neste gang åpner den der du var.")),
  ])}
</section>

<section class="band night">
  <div class="inside entry">
    <div>
      <h2>{t("I need to see the picture too.", "Jeg må se bildet også.")}</h2>
      <p>{t("Click the sentence, and the video goes there. The subtitle is on the picture. Drag it where you want it.", "Klikk på setningen, så går videoen dit. Underteksten står på bildet. Dra den dit du vil ha den.")}</p>
      {more(lang, "guide", t("Video and subtitles", "Video og undertekster"), "#video")}
    </div>
    {shot(lang, "film", alt["film"])}
  </div>
</section>

<section class="entry">
  <div>
    <h2>{t("The same name is wrong all the way through.", "Det samme navnet er feil hele veien.")}</h2>
    <p>{t("Correct it everywhere at once, or look at each place first. Ravn also shows words spelled almost the same. One <kbd>Ctrl</kbd>+<kbd>Z</kbd> takes it all back.", "Rett det overalt på én gang, eller se på hvert sted først. Ravn viser også ord som er skrevet nesten likt. Én <kbd>Ctrl</kbd>+<kbd>Z</kbd> angrer alt.")}</p>
    {more(lang, "guide", t("Names and speakers", "Navn og talere"), "#names")}
  </div>
  {shot(lang, "replace", alt["replace"])}
</section>

<section class="split">
  <h2>{t("I already have a transcript.", "Jeg har en utskrift fra før.")}</h2>
  <div class="prose">
    <p>{t("Word, plain text, Markdown, subtitles or Whisper's JSON: open it with its recording, and go on in Ravn.", "Word, ren tekst, Markdown, undertekster eller JSON fra Whisper: Åpne den sammen med opptaket, og fortsett i Ravn.")}</p>
    <p>{t("No times in it, or the wrong ones? Ravn listens and finds when each word is said, without changing a letter.", "Mangler den tider, eller er de feil? Ravn lytter og finner når hvert ord blir sagt, uten å endre en bokstav.")}</p>
    {more(lang, "guide", t("Bring a transcript", "Ta med en utskrift"), "#import")}
  </div>
</section>

<section class="entry">
  <div>
    <h2>{t("That one I want to quote.", "Det der vil jeg sitere.")}</h2>
    <p>{t("Highlight it, and it is highlighted in Word too.", "Marker det, så er det markert i Word også.")}</p>
    {more(lang, "guide", t("Bold, italic and colours", "Fet, kursiv og farger"), "#style")}
  </div>
  {shot(lang, "style", alt["style"])}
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
        (t("Go to a sentence", "Gå til en setning"), t("Click", "Klikk")),
        (t("Play from the cursor", "Spill av fra markøren"), k("Ctrl", "J")),
        (t("Play from a word", "Spill av fra et ord"), k("Ctrl") + t(" and click", " og klikk")),
        (t("Five seconds back, or on", "Fem sekunder tilbake eller fram"), k("Alt", "←") + " " + k("Alt", "→")),
        (t("Slower, or faster", "Saktere eller fortere"), k("Alt", "−") + " " + k("Alt", "+")),
        (t("The turn before, or after", "Forrige eller neste replikk"), k("Ctrl", "↑") + " " + k("Ctrl", "↓")),
        (t("Give this to speaker 1&nbsp;to&nbsp;9", "Gi dette til taler 1&nbsp;til&nbsp;9"), k("Ctrl", "1") + " … " + k("Ctrl", "9")),
        (t("Split a turn, or join two", "Del en replikk, eller slå sammen to"), k(enter) + " " + k(back)),
        (t("The next doubtful word", "Neste usikre ord"), k("F8")),
        (t("Checked to here", "Rettet hit"), k("Ctrl", enter)),
        (t("The first turn that is not checked", "Første replikk som ikke er rettet"), k("F7")),
        (t("Find a word or a time", "Finn et ord eller et tidspunkt"), k("Ctrl", "F")),
        (t("Find and replace", "Finn og erstatt"), k("Ctrl", "H")),
        (t("Bold, italic, underline", "Fet, kursiv, understreket"), k("Ctrl", "B") + " " + k("Ctrl", "I") + " " + k("Ctrl", "U")),
        (t("Highlight yellow", "Marker med gult"), k("Ctrl", "Shift", "H")),
        (t("Larger or smaller text", "Større eller mindre tekst"), k("Ctrl", "+") + " " + k("Ctrl", "−")),
        (t("Timing", "Tider"), k("Ctrl", "T")),
        (t("Show or hide the video", "Vis eller skjul videoen"), k("F9")),
        (t("Show or hide subtitles", "Vis eller skjul undertekster"), k("Shift", "F9")),
        (t("Undo, or redo", "Angre eller gjør&nbsp;om"), k("Ctrl", "Z") + " " + k("Ctrl", "Shift", "Z")),
        (t("Copy with name and time", "Kopier med navn og tid"), k("Ctrl", "Shift", "C")),
        (t("Export", "Eksporter"), k("Ctrl", "E")),
        (t("All commands", "Alle kommandoer"), k("Ctrl", "Shift", "P")),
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
    (t("Drop it on the window", "Slipp det på vinduet"), t("Sound or video: MP3, M4A, WAV, FLAC, MP4, MOV and more.", "Lyd eller video: MP3, M4A, WAV, FLAC, MP4, MOV og flere.")),
    (t("Say what is spoken", "Si hva som snakkes"), t("Norwegian, English, both, or another European language. If you know how many people are speaking, say that too.", "Norsk, engelsk, begge deler eller et annet europeisk språk. Vet du hvor mange som snakker, sier du det også.")),
    (t("Start before it is done", "Begynn før den er ferdig"), t("The text comes in from the beginning, and you can correct it while the rest is being written. Ravn never changes a word you have typed.", "Teksten kommer fra begynnelsen av, og du kan rette mens resten blir skrevet. Ravn endrer aldri et ord du har skrevet.")),
])}
{part("import", t("Or bring a transcript", "Eller ta med en utskrift"), [
    (t("Open what you have", "Åpne det du har"), t("Word (.docx), plain text, Markdown, SRT, VTT or Whisper's JSON. Drop it on the window, or choose <b>Import a transcript…</b> Your file stays as it was.", "Word (.docx), ren tekst, Markdown, SRT, VTT eller JSON fra Whisper. Slipp filen på vinduet, eller velg <b>Importer en utskrift …</b> Filen din blir som den var.")),
    (t("Keep the recording beside it", "Ha opptaket ved siden av"), t("With the same name in the same folder, it comes along by itself. If not, Ravn asks where it is.", "Har det samme navn og ligger i samme mappe, blir det med av seg selv. Hvis ikke spør Ravn hvor det er.")),
    (t("A text without times", "En tekst uten tider"), t("Press <b>Auto-sync</b>. Ravn listens and gives each word its time. It takes as long as transcribing, and changes no letter.", "Trykk <b>Synkroniser alt</b>. Ravn lytter og gir hvert ord sin tid. Det tar like lang tid som å transkribere, og endrer ingen bokstav.")),
], shot(lang, "import", alt["import"]))}
{part("listen", t("Listen and correct", "Lytt og rett"), [
    (t("Click a sentence", "Klikk på en setning"), t(f"The recording goes there. Hold {k('Ctrl')} and click a word to play from that word.", f"Opptaket går dit. Hold {k('Ctrl')} og klikk på et ord for å spille av fra ordet.")),
    (t("Tab plays and stops", "Tab spiller av og stopper"), t("Each time it stops, it steps back a second and a half. How far is up to you, in Settings.", "Hver gang den stopper, går den halvannet sekund tilbake. Hvor langt bestemmer du i Innstillinger.")),
    (t("Type while it plays", "Skriv mens lyden går"), t("The text stays with you while the sound goes on. <b>Back to the sound</b> takes you to the word being said.", "Teksten blir hos deg mens lyden går videre. <b>Tilbake til lyden</b> tar deg til ordet som blir sagt.")),
    (t("A hard passage", "Et vanskelig sted"), t(f"Slow down to half speed with {k('Alt', '−')}, or go five seconds back with {k('Alt', '←')}. Through the easy parts you can go up to double.", f"Senk farten til det halve med {k('Alt', '−')}, eller gå fem sekunder tilbake med {k('Alt', '←')}. Der det går lett, kan du doble farten.")),
    (t("Go to a time", "Gå til et tidspunkt"), t(f"Write 1:09 in {k('Ctrl', 'F')} and you are there. Or drag the sound waves in the player.", f"Skriv 1:09 i {k('Ctrl', 'F')} så er du der. Eller dra i lydbølgene i avspilleren.")),
], shot(lang, "play", alt["play"], eager=True))}
{part("video", t("Video and subtitles", "Video og undertekster"), [
    (t("The picture goes where you click", "Bildet går dit du klikker"), t(f"The video is beside the text, or above it in a narrow window. {k('F9')} hides it.", f"Videoen står ved siden av teksten, eller over den i et smalt vindu. {k('F9')} skjuler den.")),
    (t("Move a subtitle", "Flytt en undertekst"), t("Drag it to one of nine places. Select several turns to move them together. SRT and VTT files keep the place.", "Dra den til en av ni plasser. Marker flere replikker for å flytte dem sammen. SRT- og VTT-filene beholder plassen.")),
    (t("Only the picture", "Bare bildet"), t(f"{k('Shift', 'F9')} hides the subtitles.", f"{k('Shift', 'F9')} skjuler undertekstene.")),
], shot(lang, "film", alt["film"]))}
{part("timing", t("When the times are off", "Når tidene er feil"), [
    (t("A little early or late", "Litt for tidlig eller sent"), t(f"{k('Ctrl', 'T')} moves the times by 0.1 or 1 second: all of them, or the turns you have selected.", f"{k('Ctrl', 'T')} flytter tidene 0,1 eller 1 sekund: alle sammen, eller replikkene du har markert.")),
    (t("Sync", "Synkroniser"), t("Stop where you hear a word, click the word, and press <b>Sync</b>. If the times drift apart later on, do it once more near the end.", "Stopp der du hører et ord, klikk på ordet, og trykk <b>Synkroniser</b>. Glir tidene fra hverandre lenger ute, gjør du det én gang til mot slutten.")),
    (t("Auto-sync", "Synkroniser alt"), t("Ravn listens and gives each word its time again, also when something is cut out of the middle.", "Ravn lytter og gir hvert ord tid på nytt, også når noe er klippet bort midt i.")),
], shot(lang, "timing", alt["timing"]))}
{part("doubt", t("Words the model was unsure of", "Ord modellen var usikker på"), [
    (t("A line under the word", "En strek under ordet"), t(f"In English and other European languages, words the model was unsure of are underlined. {k('F8')} goes to the next one.", f"På engelsk og andre europeiske språk får ord modellen var usikker på, en strek under seg. {k('F8')} går til det neste.")),
    (t("Not in Norwegian", "Ikke på norsk"), t("The Norwegian model does not say which words it is unsure of, so nothing is marked there.", "Den norske modellen sier ikke fra om hvilke ord den er usikker på. I norsk tekst er derfor ingenting merket.")),
    (t("No line does not mean right", "Uten strek er ikke det samme som riktig"), t("The model can be wrong where it was sure. It can even write something nobody said. The only check is to listen.", "Modellen kan ta feil der den var sikker. Den kan til og med skrive noe ingen har sagt. Det eneste som hjelper, er å lytte.")),
])}
{part("names", t("Names and terms", "Navn og faguttrykk"), [
    (t("Once is enough", "Én gang er nok"), t(f"{k('Ctrl', 'H')} finds the name and changes it in every place, or one at a time. One {k('Ctrl', 'Z')} takes it back.", f"{k('Ctrl', 'H')} finner navnet og retter det alle steder, eller ett om gangen. Én {k('Ctrl', 'Z')} angrer.")),
    (t("Spelled in several ways", "Skrevet på flere måter"), t("Under the search, <b>Also spelled</b> shows words in the text that are spelled almost the same. Press those that are the same name, and they are replaced in the same go.", "Under søket viser <b>Også skrevet</b> ord i teksten som er skrevet nesten likt. Trykk på dem som er det samme navnet, så blir de erstattet samtidig.")),
    (t("Per, but not person", "Per, men ikke person"), t("<b>Whole words</b> leaves longer words with the same letters alone.", "<b>Hele ord</b> lar lengre ord med de samme bokstavene være i fred.")),
], shot(lang, "replace", alt["replace"]))}
{part("speakers", t("Who said it", "Hvem som sa det"), [
    (t("Give them names", "Gi dem navn"), t("Ravn tells the voices apart and numbers them. Click one in the margin and write the name: it changes everywhere, and in every export.", "Ravn skiller stemmene og gir dem nummer. Klikk på en av dem i margen og skriv navnet, så endres det overalt og i alle eksporter.")),
    (t("When it cut in the wrong place", "Når den har delt på feil sted"), t(f"Press {k(enter)} where the other person starts, and {k('Ctrl', '2')} to give the rest to speaker 2.", f"Trykk {k(enter)} der den andre begynner, og {k('Ctrl', '2')} for å gi resten til taler 2.")),
    (t("Two speakers who are one", "To talere som er samme person"), t("Give both the same name, and they become one.", "Gi begge samme navn, så blir de til én.")),
    (t("The same person next time", "Samme person neste gang"), t(f'Turn on <b>Remember this voice</b> under the name, and Ravn fills it in when it hears that voice in a later recording. If it is in doubt, the number stays. It is off until you turn it on. Ask the person first. <a href="{url(lang, "private")}#voices">What is kept</a>', f'Slå på <b>Husk denne stemmen</b> under navnet, så fyller Ravn det inn når den hører stemmen i et senere opptak. Er den i tvil, blir nummeret stående. Det er av til du slår det på. Spør personen først. <a href="{url(lang, "private")}#voices">Hva som lagres</a>')),
], shot(lang, "who", alt["who"]))}
{part("style", t("Bold, italic and colours", "Fet, kursiv og farger"), [
    (t("Words or whole turns", "Ord eller hele replikker"), t(f"Select them, and the buttons appear. Or use {k('Ctrl', 'B')}, {k('Ctrl', 'I')}, {k('Ctrl', 'U')}, and {k('Ctrl', 'Shift', 'H')} for yellow.", f"Marker dem, så kommer knappene fram. Eller bruk {k('Ctrl', 'B')}, {k('Ctrl', 'I')}, {k('Ctrl', 'U')}, og {k('Ctrl', 'Shift', 'H')} for gult.")),
    (t("The whole text", "Hele teksten"), t("<b>Aa</b> in the player has the font, the size and the line spacing.", "<b>Aa</b> i avspilleren har skrift, størrelse og linjeavstand.")),
    (t("In the export", "I eksporten"), t("Word, NVivo, MAXQDA and Markdown files keep them, and Word the font and size too. Subtitles keep bold, italic and underline. Plain text keeps none.", "Filer til Word, NVivo, MAXQDA og Markdown får dem med, og Word også skrift og størrelse. Undertekster får med fet, kursiv og understreket. Ren tekst får ingenting.")),
], shot(lang, "style", alt["style"]))}
{part("later", t("Stop, and carry on another day", "Stopp, og fortsett en annen dag"), [
    (t("It saves by itself", "Den lagrer av seg selv"), t("The text is in a file of its own beside the recording. The recording is never changed.", "Teksten ligger i en egen fil ved siden av opptaket. Selve opptaket blir aldri endret.")),
    (t("Checked to here", "Rettet hit"), t(f"{k('Ctrl', enter)} marks everything above the cursor as checked, with a line in the margin. {k('F7')} takes you to the first turn that isn't.", f"{k('Ctrl', enter)} merker alt over markøren som rettet, med en strek i margen. {k('F7')} tar deg til den første replikken som ikke er det.")),
    (t("Yesterday's version", "Gårsdagens versjon"), t("<b>Earlier versions</b> in the menu has one for every hour you worked, up to forty. It opens as a file of its own, and today's text stays as it is.", "<b>Tidligere versjoner</b> i menyen har én for hver time du har arbeidet, opptil førti. Den åpnes som en egen fil, og dagens tekst blir som den er.")),
])}
<section class="step" id="export">
  <h2>{t("Hand it on", "Lever det videre")}</h2>
  <div class="does"><div><h3>{t("Say where it is going", "Si hvor teksten skal")}</h3><p>{t(f"{k('Ctrl', 'E')} lays the text out for the program you choose.", f"{k('Ctrl', 'E')} setter opp teksten for programmet du velger.")}</p></div>
  <div><h3>{t("Laid out for, not tested in", "Satt opp for, ikke prøvd i")}</h3><p>{t("The layouts for NVivo, MAXQDA and ATLAS.ti follow those programs' own instructions. We have not yet tried them in the programs themselves, so try a short file first.", "Oppsettene for NVivo, MAXQDA og ATLAS.ti følger veiledningene til programmene. Vi har ikke prøvd dem i selve programmene ennå, så prøv med en kort fil først.")}</p></div>
  <div><h3>{t("Just one quote", "Bare ett sitat")}</h3><p>{t(f"Select it and press {k('Ctrl', 'Shift', 'C')}. The name and the time come with it.", f"Marker det og trykk {k('Ctrl', 'Shift', 'C')}. Navnet og tiden blir med.")}</p></div></div>
  <ul class="exports">{"".join(f"<li><h3>{a}</h3><code>{b}</code><p>{c}</p></li>" for a, b, c in exports)}</ul>
</section>
{part("commands", t("Every command in one list", "Alle kommandoer i én liste"), [
    (t("Type a word of it", "Skriv et ord av den"), t(f"{k('Ctrl', 'Shift', 'P')} finds everything Ravn can do, and shows the key.", f"{k('Ctrl', 'Shift', 'P')} finner alt Ravn kan gjøre, og viser tasten.")),
    (t("Choose your own keys", "Velg dine egne taster"), t("<b>Edit shortcuts</b> opens the file with your keys. It is written as in VS Code.", "<b>Rediger snarveier</b> åpner filen med tastene dine. Den skrives som i VS Code.")),
    (t("Used to Vim or Emacs?", "Vant til Vim eller Emacs?"), t("Choose their keys in <b>Settings</b>. The arrows still go by the lines you see.", "Velg tastene derfra i <b>Innstillinger</b>. Pilene følger fortsatt linjene du ser.")),
    (t("Back to where you were", "Tilbake dit du var"), t(f"After a jump, {k('Ctrl', 'Alt', '−')} takes you back and {k('Ctrl', 'Shift', '−')} forward again.", f"Etter et hopp tar {k('Ctrl', 'Alt', '−')} deg tilbake og {k('Ctrl', 'Shift', '−')} fram igjen.")),
], shot(lang, "palette", alt["palette"]))}
<section class="step wordy" id="keys">
  <h2>{t("The keys", "Tastene")}</h2>
  <div><dl class="keys">{"".join(f"<div><dt>{a}</dt><dd>{b}</dd></div>" for a, b in keys)}</dl>
  <p class="fine">{t(f"These are the usual keys on Linux. {k('F1')} shows them in the app.", f"Dette er de vanlige tastene på Linux. {k('F1')} viser dem i appen.")}</p></div>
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
    (t("Among Ravn's own files", "Blant Ravns egne filer"), t("Earlier versions of your transcripts, a list of the files you opened last, and the speech models. Settings shows where. On Linux it is <code>~/.local/share/ravn</code>.", "Tidligere versjoner av utskriftene, en liste over filene du åpnet sist, og talemodellene. Innstillinger viser hvor. På Linux er det <code>~/.local/share/ravn</code>.")),
    (t('<span id="voices">Voices</span>', '<span id="voices">Stemmer</span>'), t("Only of people you have turned on <b>Remember this voice</b> for: the name, and numbers that say what the voice is like, not sound. They can identify a person, so ask first. They are among Ravn's own files, never in a transcript or an export. <b>Forget</b> in Settings removes them.", "Bare for dem du har slått på <b>Husk denne stemmen</b> for: navnet, og tall som beskriver stemmen, ikke lyd. De kan identifisere en person, så spør først. De ligger blant Ravns egne filer, aldri i en utskrift eller en eksport. <b>Glem</b> i Innstillinger fjerner dem.")),
    (t("When the project ends", "Når prosjektet er slutt"), t("Delete the recording, the <code>.ravn</code> file, what you exported, and the folder <code>versions</code> among Ravn's own files. Forget the voices you no longer need. Remember your backups.", "Slett opptaket, <code>.ravn</code>-filen, det du har eksportert, og mappen <code>versions</code> blant Ravns egne filer. Glem stemmene du ikke trenger lenger. Husk sikkerhetskopiene.")),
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
    not_yet = t("Being made. Nobody has run it on a real machine yet, so there is nothing to download.", "Under arbeid. Ingen har kjørt den på en ordentlig maskin ennå, så det er ingenting å laste ned.")
    return page_head(t("Download Ravn", "Last ned Ravn"), t("Ravn is ready for Linux. The Mac and Windows versions are still being made.", "Ravn er klar for Linux. Versjonene for Mac og Windows er fortsatt under arbeid.")) + f"""
<ul class="platforms">
  <li><h2>Linux</h2><p>{t("For 64-bit PCs (x86_64), with GTK 4.14 and libadwaita 1.5 or later, as on Ubuntu 24.04.", "For 64-bits PC-er (x86_64), med GTK 4.14 og libadwaita 1.5 eller nyere, som på Ubuntu 24.04.")}</p><a class="button" href="{RELEASES}">{t("Get it on GitHub", "Hent på GitHub")}</a></li>
  <li><h2>Mac</h2><p>{not_yet}</p></li>
  <li><h2>Windows</h2><p>{not_yet}</p></li>
</ul>
<section class="split">
  <h2>{t("Install it on Linux", "Installer på Linux")}</h2>
  {rows([
    (t("Unpack and install", "Pakk ut og installer"), t("Download <code>ravn-linux-x86_64.tar.gz</code>, and in the folder it is in, run:", "Last ned <code>ravn-linux-x86_64.tar.gz</code>, og kjør dette i mappen den ligger i:")
        + "</p><pre tabindex=\"0\"><code>tar xf ravn-linux-x86_64.tar.gz\nravn-linux-x86_64/install.sh</code></pre><p>"
        + t("It installs for you alone and needs no administrator password. If this computer lacks something Ravn uses, it says what.", "Den installerer bare for deg og trenger ikke administratorpassord. Mangler maskinen noe Ravn bruker, sier den hva.")),
    (t("On Arch Linux", "På Arch Linux"), t(f'<a href="{SOURCE}">The source</a> has a package you build yourself: <code>cd packaging/arch</code>, then <code>makepkg -si</code>.', f'I <a href="{SOURCE}">kildekoden</a> ligger en pakke du bygger selv: <code>cd packaging/arch</code>, så <code>makepkg -si</code>.')),
    (t("To remove it", "Slik fjerner du den"), t("Run <code>~/.local/lib/ravn/uninstall.sh</code>. Your transcripts are left alone, and it says where the speech models and earlier versions are.", "Kjør <code>~/.local/lib/ravn/uninstall.sh</code>. Utskriftene får ligge, og den sier hvor talemodellene og de tidligere versjonene er.")),
  ])}
</section>
<section class="split">
  <h2>{t("The first time", "Den første gangen")}</h2>
  {facts([
    (t("Drop a recording or a transcript on the window", "Slipp et opptak eller en utskrift på vinduet"), t("For a recording, Ravn asks what language is spoken.", "For et opptak spør Ravn hvilket språk som snakkes.")),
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
