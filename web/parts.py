"""What the pages of the website are put together from: the frame, the pictures, and the ways of setting a text."""
import os
from typing import NamedTuple

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.join(HERE, "..", "site")
SITE = "https://ravn.michelli.no"
SOURCE = "https://github.com/mmichelli/ravn"
GITHUB = SOURCE
RELEASES = SOURCE + "/releases/latest"
V = "4"  # bump when style.css or a picture changes, so browsers fetch them again

class Page(NamedTuple):
    url: str
    name: str
    title: str
    about: str


# Title and description.  Each title starts with what the visitor is looking for.  web/pages.py adds its own.
FIRST = {
    "en": {
        "home": ("Ravn: correct a long transcript while you listen", "Ravn writes a first draft of your recording on your own computer. Then you correct the text while the sound plays, from the keyboard. For interviews and other long recordings."),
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


ADDRESS = {"home": ("", "no/", "Ravn", "Ravn"), "guide": ("guide/", "no/veiledning/", "Guide", "Veiledning"), "private": ("privacy/", "no/personvern/", "Privacy", "Personvern"),
           "download": ("download/", "no/last-ned/", "Download", "Last ned")}
META = {lang: {page: Page("/" + ADDRESS[page][i], ADDRESS[page][2 + i], *FIRST[lang][page]) for page in ADDRESS} for i, lang in enumerate(("en", "nb"))}
CHAPTERS = ["record", "exact", "time", "method", "errors", "unheard", "consent", "names", "readable", "analysis"]
NAV = ["uses", "guide", "handbook", "private", "questions"]
FOOT = [(("What do you have to write out?", "Hva skal du skrive ut?"), ["research", "oral", "press", "subs", "hours", "fix"]),
        (("Ravn", "Ravn"), ["uses", "guide", "handbook", "languages", "private", "questions", "download"]),
        (("Good to know", "Godt å vite"), ["limits", "others", "credits", "terms"])]

# The page in the bar that a page belongs to.
WITHIN = {"handbook": CHAPTERS, "uses": FOOT[0][1]}


def words(lang):
    return lambda en, nb: en if lang == "en" else nb


def url(lang, page):
    return META[lang][page].url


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
    title, about = META[lang][page].title, META[lang][page].about
    here = SITE + url(lang, page)

    def current(p):
        if p == page:
            return ' aria-current="page"'
        return ' class="within"' if page in WITHIN.get(p, ()) else ""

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
    def to(p):
        return f'<a href="{url(lang, p)}"{current(p)}>{META[lang][p].name}</a>'

    def column(title, listed):
        links = "".join(link(lang, p, META[lang][p].name) for p in listed)
        return f'<div><p class="footer-h">{t(*title)}</p>{links}'

    elsewhere = f'<a href="{SOURCE}">{t("Source", "Kildekode")}</a><a href="https://elg.michelli.no/{t("", "no/")}">{t("Elg, for meetings", "Elg, for møter")}</a>'
    pages = "".join(to(p) for p in NAV)
    foot = "</div>".join(column(*c) for c in FOOT) + elsewhere + "</div>"
    return head(lang, title, about, extra) + f"""<body>
<a class="skip" href="#main">{t('To the text', 'Til innholdet')}</a>
<header class="bar">
  <a class="brand" href="{url(lang, 'home')}"{current('home')}><img src="/img/ravn-mark.svg?v={V}" alt="" width="42" height="42"><span>Ravn</span></a>
  <nav aria-label="{t('Pages', 'Sider')}">
    <span class="pages">{pages}</span>
    <a class="lang-switch" href="{url(other, page)}" hreflang="{other}" lang="{other}"><img class="flag" src="/img/flag-{'no' if lang == 'en' else 'gb'}.svg" alt="" width="22" height="16">{t('Norsk', 'English')}</a>
    <a class="nav-get" href="{url(lang, 'download')}"{current('download')}>{t('Download', 'Last ned')}</a>
  </nav>
</header>

<main id="main">
{body.strip()}
</main>

<footer>
  <p class="motto">{t('Every word, once more.', 'Hvert ord, én gang til.')}</p>
  <div class="footer-cols">{foot}</div>
  <p class="fine">{t('Ravn is free and open source, under the MIT licence. This site has no cookies and no tracking.', 'Ravn er gratis og har åpen kildekode, med MIT-lisens. Nettstedet har ingen informasjonskapsler og ingen sporing.')}</p>
</footer>
</body>
</html>
"""


def scene(name, alt):
    src = f"/img/scene-{name}-%s.svg?v={V}"
    return f'<picture class="scene"><source srcset="{src % "evening"}" media="(prefers-color-scheme: dark)"><img src="{src % "day"}" alt="{alt}" width="1200" height="896"></picture>'


def shot(lang, name, alt="", eager=False):
    """A real picture of the app, light or dark as the page is; on a phone, of a narrow window."""
    alt = alt or alts(lang)[name]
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


def link(lang, page, label):
    return f'<a href="{url(lang, page)}">{label}</a>'


def keys(*names):
    return "+".join(f"<kbd>{k}</kbd>" for k in names)


def part(title, body):
    """A heading on the left, what there is to say beside it."""
    return f'\n<section class="split"><h2>{title}</h2><div>{body}</div></section>'


def prose(*paragraphs):
    return '<div class="prose">' + "".join(f"<p>{p}</p>" for p in paragraphs) + "</div>"


def bullets(items):
    return "<ul>" + "".join(f"<li>{i}</li>" for i in items) + "</ul>\n"


def table(head_, lines):
    """On a phone each row stands by itself, with the headings in it."""
    return ('<div class="table"><table><thead><tr>' + "".join(f"<th>{h}</th>" for h in head_) + "</tr></thead><tbody>"
            + "".join("<tr>" + "".join(f'<td data-label="{h}">{cell}</td>' for h, cell in zip(head_, row)) + "</tr>" for row in lines) + "</tbody></table></div>")


def read_on(lang, pages_):
    t = words(lang)
    return part(t("Read on", "Les videre"), rows([(link(lang, p, META[lang][p].name), META[lang][p].about) for p in pages_]))


def situation(lang, h1, lede, picture, said, body, onward):
    return page_head(h1, lede, picture) + f'<p class="said">{said}</p>' + body + read_on(lang, onward)


def chapter(lang, me, lede, body, in_ravn, picture=""):
    """A chapter of the handbook: the list of chapters beside it, what Ravn does about it, and the next one."""
    t, i = words(lang), CHAPTERS.index(me)
    items = ""
    for c in CHAPTERS:
        here = ' aria-current="page"' if c == me else ""
        items += f'<li><a href="{url(lang, c)}"{here}>{META[lang][c].name}</a></li>'
    after = CHAPTERS[i + 1] if i + 1 < len(CHAPTERS) else None
    onward = f'<p class="next"><span>{t("Next chapter", "Neste kapittel")}</span>{link(lang, after, META[lang][after].name)}</p>' if after else ""
    return page_head(META[lang][me].name, lede, picture) + f"""
<div class="chapter">
<nav aria-label="{t("Chapters", "Kapitler")}"><p><a href="{url(lang, "handbook")}">{t("Handbook", "Håndbok")}</a></p><ol>{items}</ol></nav>
<article>{body}
<aside><h2>{t("In Ravn", "I Ravn")}</h2>{bullets(in_ravn)}</aside>{onward}</article>
</div>"""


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
