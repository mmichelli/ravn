#!/usr/bin/env python3
"""Builds the website (site/) in English and Norwegian:  python3 web/build.py

Every page is written twice, once per language, from the same pieces, so the two never drift apart.  Edit there, not in site/:

  front.py     the front page
  pages.py     what brings people here: one page for each situation
  handbook.py  how to transcribe a recording, in ten chapters
  known.py     languages, questions, limits, the alternatives, for IT, thanks and terms
  build.py     the app (the guide), privacy and download
  parts.py     what they are all put together from;  sources.py  the links to where things are from

The drawings come from web/draw.py; the pictures of the app are real.
"""
import re
import front, handbook, known, pages
from parts import *
from parts import META, Page
from sources import UBUNTU_HAS

# ---- The pages. ------------------------------------------------------------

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
        (t("Five seconds back, or forward", "Fem sekunder tilbake eller fram"), k("Alt", "←") + " " + k("Alt", "→")),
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
        ("Markdown", ".md", t("For Obsidian and other note programs.", "For Obsidian og andre notatprogrammer.")),
    ]
    return page_head(t("From a recording to a text you can vouch for", "Fra opptak til en tekst du kan stå inne for"),
                     t("The draft is the computer's job. This is about yours: listening, correcting, and handing the text on.", "Utkastet tar maskinen seg av. Dette handler om din del: å lytte, rette og levere teksten videre."), under=get(lang)) + f"""
{part("start", t("Open a recording", "Åpne et opptak"), [
    (t("Drop it on the window", "Slipp det i vinduet"), t("Sound or video: MP3, M4A, WAV, FLAC, MP4, MOV and more.", "Lyd eller video: MP3, M4A, WAV, FLAC, MP4, MOV og flere.")),
    (t("Say which language is spoken", "Si hvilket språk som snakkes"), t("Norwegian, English, both, or one of 24 other languages. If you know how many people are speaking, say that too.", "Norsk, engelsk, begge deler eller et av 24 andre språk. Vet du hvor mange som snakker, sier du det også.")),
    (t("Start before it is done", "Begynn før den er ferdig"), t("The beginning of the text comes first, and you can correct it while the rest is being written. Ravn never changes a word you have typed.", "Begynnelsen av teksten kommer først, og du kan rette mens resten blir skrevet. Ravn endrer aldri et ord du har skrevet.")),
])}
{part("import", t("Or bring a transcript", "Eller ta med en transkripsjon"), [
    (t("Open what you have", "Åpne det du har"), t("Word (.docx), plain text, Markdown, SRT, VTT or Whisper's JSON. Drop it on the window, or choose <b>Import a transcript…</b> Your file is not touched.", "Word (.docx), ren tekst, Markdown, SRT, VTT eller JSON fra Whisper. Slipp filen i vinduet, eller åpne den fra menyen. Filen din blir ikke rørt.")),
    (t("Keep the recording beside it", "Ha opptaket ved siden av"), t("With the same name in the same folder, Ravn finds it by itself. If not, Ravn asks where it is.", "Har det samme navn og ligger i samme mappe, blir det med av seg selv. Hvis ikke, spør Ravn hvor det er.")),
    (t("A text without times", "En tekst uten tider"), t("Press <b>Auto-sync</b>. Ravn listens and gives each word its time. It takes as long as transcribing, and does not change a letter.", "Trykk på <b>Synkroniser alt</b>. Ravn lytter og gir hvert ord sin tid. Det tar like lang tid som å transkribere, og ikke en bokstav blir endret.")),
], shot(lang, "import", alt["import"]))}
{part("listen", t("Listen and correct", "Lytt og rett"), [
    (t("Click a sentence", "Klikk på en setning"), t(f"The recording goes there. Hold {k('Ctrl')} and click a word to play from that word.", f"Opptaket går dit. Hold {k('Ctrl')} nede og klikk på et ord for å spille av fra ordet.")),
    (t("Tab plays and stops", "Tab spiller av og stopper"), t("Each time it stops, it steps back a second and a half. How far is up to you, in Settings.", "Hver gang den stopper, går den halvannet sekund tilbake. Hvor langt den går, bestemmer du i Innstillinger.")),
    (t("Type while it plays", "Skriv mens lyden går"), t("The text does not scroll away while the sound goes on. <b>Back to the sound</b> takes you to the word being said.", "Teksten blir hos deg mens lyden går videre. Med <b>Tilbake til lyden</b> kommer du til ordet som blir sagt.")),
    (t("A hard passage", "Et vanskelig sted"), t(f"Slow down to half speed with {k('Alt', '−')}, or go back five seconds with {k('Alt', '←')}. Through the easy parts you can go up to double.", f"Senk farten til det halve med {k('Alt', '−')}, eller gå fem sekunder tilbake med {k('Alt', '←')}. Der det går lett, kan du doble farten.")),
    (t("Go to a time", "Gå til et tidspunkt"), t(f"Press {k('Ctrl', 'F')}, type 1:09, and you are there. Or drag the sound waves in the player.", f"Trykk {k('Ctrl', 'F')} og skriv 1:09, så er du der. Eller dra i lydbølgene i avspilleren.")),
], shot(lang, "play", alt["play"], eager=True))}
{part("doubt", t("Words the model was unsure of", "Ord modellen var usikker på"), [
    (t("A line under the word", "En strek under ordet"), t(f"In every language but Norwegian, words the model was unsure of are underlined. {k('F8')} goes to the next one.", f"På alle språk unntatt norsk setter Ravn en strek under ord modellen var usikker på. {k('F8')} går til det neste.")),
    (t("Not in Norwegian", "Ikke på norsk"), t("The Norwegian model does not say which words it is unsure of, so nothing is marked there.", "Den norske modellen sier ikke fra om hvilke ord den er usikker på. I norsk tekst er derfor ingenting merket.")),
    (t("A word with no line can still be wrong", "Uten strek er ikke det samme som riktig"), t("The model can be wrong where it was sure. It can even write something nobody said. The only check is to listen.", "Modellen kan ta feil der den var sikker. Den kan til og med skrive noe ingen har sagt. Det eneste som hjelper, er å lytte.")),
])}
{part("names", t("Names and terms", "Navn og faguttrykk"), [
    (t("Once is enough", "Én gang er nok"), t(f"{k('Ctrl', 'H')} finds the name and changes it in every place, or one at a time. One {k('Ctrl', 'Z')} takes it back.", f"{k('Ctrl', 'H')} finner navnet og retter det alle steder, eller ett om gangen. Ett trykk på {k('Ctrl', 'Z')} angrer.")),
    (t("Spelled in several ways", "Skrevet på flere måter"), t("Under the search, <b>Also spelled</b> shows words in the text that are spelled almost the same. Press those that are the same name, and they are replaced at the same time.", "Under søket står <b>Også skrevet</b>, med ord i teksten som er skrevet nesten likt. Trykk på dem som er det samme navnet, så blir de erstattet samtidig.")),
    (t("Per, but not person", "Per, men ikke person"), t("<b>Whole words</b> leaves alone the longer words that contain the same letters.", "<b>Hele ord</b> lar lengre ord med de samme bokstavene være i fred.")),
], shot(lang, "replace", alt["replace"]))}
{part("speakers", t("Who said it", "Hvem som sa det"), [
    (t("Give them names", "Gi dem navn"), t("Ravn tells the voices apart, numbers them, and starts a new turn each time another person speaks. Click a number in the margin and type the name: it changes everywhere, and in everything you export.", "Ravn skiller stemmene, gir dem nummer og begynner på en ny replikk hver gang en annen snakker. Klikk på et nummer i margen og skriv navnet, så endres det overalt, også i det du eksporterer.")),
    (t("When it has split in the wrong place", "Når den har delt på feil sted"), t(f"Press {k(enter)} where the other person starts, and {k('Ctrl', '2')} to give the rest to speaker 2.", f"Trykk {k(enter)} der den andre begynner, og {k('Ctrl', '2')} for å gi resten til taler 2.")),
    (t("Two speakers who are one", "To talere som er samme person"), t("Give both the same name, and they become one.", "Gi begge samme navn, så blir de til én.")),
    (t("The same person next time", "Samme person neste gang"), t(f'Turn on <b>Remember this voice</b> under the name, and Ravn fills it in when it hears that voice in a later recording. If it is in doubt, the number stays. The switch is off until you turn it on. Ask the person first. <a href="{url(lang, "private")}#voices">What is kept</a>', f'Slå på <b>Husk denne stemmen</b> under navnet, så fyller Ravn det inn når den hører stemmen i et senere opptak. Er den i tvil, blir nummeret stående. Det er av til du slår det på. Spør personen først. <a href="{url(lang, "private")}#voices">Hva som lagres</a>')),
], shot(lang, "who", alt["who"]))}
{part("style", t("Bold, italic and colours", "Fet, kursiv og farger"), [
    (t("Words or whole turns", "Ord eller hele replikker"), t(f"Select them, and the buttons appear. Or use {k('Ctrl', 'B')}, {k('Ctrl', 'I')}, {k('Ctrl', 'U')}, and {k('Ctrl', 'Shift', 'H')} for yellow.", f"Marker dem, så kommer knappene fram. Eller bruk {k('Ctrl', 'B')}, {k('Ctrl', 'I')}, {k('Ctrl', 'U')}, og {k('Ctrl', 'Shift', 'H')} for gult.")),
    (t("The whole text", "Hele teksten"), t("Under <b>Aa</b> in the player you choose the font, the size and the line spacing.", "Under <b>Aa</b> i avspilleren velger du skrift, størrelse og linjeavstand.")),
    (t("In the export", "I eksporten"), t("Word, NVivo on Windows, MAXQDA and Markdown files keep them, and Word the font and size too. Subtitles keep bold, italic and underline. Plain text keeps none.", "Filer til Word, NVivo på Windows, MAXQDA og Markdown får dem med, og Word også skrift og størrelse. Undertekster får med fet, kursiv og understreket. Ren tekst får ingenting.")),
], shot(lang, "style", alt["style"]))}
{part("later", t("Stop, and carry on another day", "Stopp, og fortsett en annen dag"), [
    (t("It saves by itself", "Den lagrer av seg selv"), t("The text is in a file of its own beside the recording. The recording is never changed.", "Teksten ligger i en egen fil ved siden av opptaket. Selve opptaket blir aldri endret.")),
    (t("Checked to here", "Rettet hit"), t(f"{k('Ctrl', enter)} marks everything above the cursor as checked, with a line in the margin. {k('F7')} takes you to the first turn that isn't.", f"{k('Ctrl', enter)} merker alt over markøren som rettet, med en strek i margen. {k('F7')} går til den første replikken som ikke er det.")),
    (t("Yesterday's version", "Gårsdagens versjon"), t("Under <b>Earlier versions</b> in the menu there is one version for every hour you worked, up to forty. A version opens as a file of its own, and today's text is not touched.", "Under <b>Tidligere versjoner</b> i menyen ligger én versjon for hver time du har arbeidet, opptil førti. En versjon åpnes som en egen fil, og dagens tekst blir ikke rørt.")),
])}
{part("video", t("Video and subtitles", "Video og undertekster"), [
    (t("The picture goes where you click", "Bildet går dit du klikker"), t(f"The video is beside the text, or above it in a narrow window. {k('F9')} hides it.", f"Videoen står ved siden av teksten, eller over den i et smalt vindu. {k('F9')} skjuler den.")),
    (t("Move a subtitle", "Flytt en undertekst"), t("Drag it to one of nine places. Select several turns to move them at the same time. SRT and VTT files keep the place.", "Dra den til en av ni plasser. Marker flere replikker for å flytte dem samtidig. SRT- og VTT-filene beholder plassen.")),
    (t("Only the picture", "Bare bildet"), t(f"{k('Shift', 'F9')} hides the subtitles.", f"{k('Shift', 'F9')} skjuler undertekstene.")),
], shot(lang, "film", alt["film"]))}
{part("timing", t("When the times are off", "Når tidene er feil"), [
    (t("A little early or late", "Litt for tidlig eller for sent"), t(f"{k('Ctrl', 'T')} moves the times by 0.1 or 1 second: all of them, or the turns you have selected.", f"{k('Ctrl', 'T')} flytter tidene 0,1 eller 1 sekund: alle sammen, eller replikkene du har markert.")),
    (t("Sync", "Synkroniser"), t("Stop where you hear a word, click the word, and press <b>Sync</b>. If the text and the sound drift apart later on, do it once more near the end.", "Stopp der du hører et ord, klikk på ordet, og trykk på <b>Synkroniser</b>. Glir tekst og lyd fra hverandre lenger ute, gjør du det én gang til mot slutten.")),
    (t("Auto-sync", "Synkroniser alt"), t("Ravn listens and gives each word its time again, even when something has been cut out of the middle.", "Ravn lytter og gir hvert ord ny tid, også når noe er klippet bort midt i.")),
], shot(lang, "timing", alt["timing"]))}
<section class="step" id="export">
  <h2>{t("Hand it on", "Lever det videre")}</h2>
  <div class="does"><div><h3>{t("Say where it is going", "Si hvor teksten skal")}</h3><p>{t(f"{k('Ctrl', 'E')} lays the text out for the program you choose.", f"{k('Ctrl', 'E')} setter opp teksten for programmet du velger.")}</p></div>
  <div><h3>{t("Not tried in the programs yet", "Ikke prøvd i programmene ennå")}</h3><p>{t("The layouts for NVivo, MAXQDA and ATLAS.ti follow those programs' own instructions. We have not yet tried them in the programs themselves, so try a short file first.", "Oppsettene for NVivo, MAXQDA og ATLAS.ti følger veiledningene til programmene. Vi har ikke prøvd dem i selve programmene ennå, så prøv med en kort fil først.")}</p></div>
  <div><h3>{t("Just one quote", "Bare ett sitat")}</h3><p>{t(f"Select it and press {k('Ctrl', 'Shift', 'C')}. The name and the time come with it.", f"Marker det og trykk {k('Ctrl', 'Shift', 'C')}. Navnet og tiden blir med.")}</p></div></div>
  <ul class="exports">{"".join(f"<li><h3>{a}</h3><code>{b}</code><p>{c}</p></li>" for a, b, c in exports)}</ul>
</section>
{part("commands", t("Every command in one list", "Alle kommandoer i én liste"), [
    (t("Type a few letters", "Skriv noen bokstaver"), t(f"{k('Ctrl', 'Shift', 'P')} finds everything Ravn can do, and shows the key.", f"{k('Ctrl', 'Shift', 'P')} finner alt Ravn kan gjøre, og viser tasten.")),
    (t("Choose your own keys", "Velg dine egne taster"), t("<b>Edit shortcuts</b> opens the file with your keys. It is written as in VS Code.", "<b>Rediger snarveier</b> åpner filen med tastene dine. Den skrives som i VS Code.")),
    (t("Used to Vim or Emacs?", "Vant til Vim eller Emacs?"), t("Choose their keys in <b>Settings</b>. The arrow keys still follow the lines you see.", "Velg tastene derfra i <b>Innstillinger</b>. Pilene følger fortsatt linjene du ser.")),
    (t("Back to where you were", "Tilbake dit du var"), t(f"After a jump, {k('Ctrl', 'Alt', '−')} takes you back and {k('Ctrl', 'Shift', '−')} forward again.", f"Etter et hopp går {k('Ctrl', 'Alt', '−')} tilbake og {k('Ctrl', 'Shift', '−')} fram igjen.")),
], shot(lang, "palette", alt["palette"]))}
<section class="step wordy" id="keys">
  <h2>{t("The keys", "Tastene")}</h2>
  <div><dl class="keys">{"".join(f"<div><dt>{a}</dt><dd>{b}</dd></div>" for a, b in keys)}</dl>
  <p class="fine">{t(f"These are the usual keys on Linux. {k('F1')} shows them in the app.", f"Dette er de vanlige tastene på Linux. {k('F1')} viser dem i appen.")}</p></div>
</section>""" + closing(lang)


def private(lang):
    t = words(lang)
    return page_head(t("The recording stays with you", "Opptaket blir hos deg"),
                     t("Ravn does all its work on your own computer. There is no account and no server that could receive your recording.", "Ravn gjør alt arbeidet på din egen maskin. Det finnes ingen konto, og ingen server som kan ta imot opptaket."), locked(t), get(lang)) + f"""
<section class="split">
  <h2>{t("What leaves the computer", "Hva som forlater maskinen")}</h2>
  {rows([
    (t("The one thing it fetches", "Det eneste den henter"), t("The speech models come from GitHub and Hugging Face the first time you use a language. Ravn says how large the download is and waits for your answer. As with any download, those two see your IP address. They see nothing about the recording.", "Talemodellene hentes fra GitHub og Hugging Face første gang du bruker et språk. Ravn sier hvor stor nedlastingen er, og venter på svar. Som ved all nedlasting ser de to IP-adressen din. De får ikke vite noe om opptaket.")),
    (t("The recording", "Opptaket"), t("Never sent. Ravn only reads it, and never changes it.", "Sendes aldri. Ravn bare leser det og endrer det aldri.")),
    (t("The text and the names", "Teksten og navnene"), t("Never sent.", "Sendes aldri.")),
    (t("Reports and updates", "Rapporter og oppdateringer"), t("Ravn sends no crash reports or usage figures, and does not look for updates. New versions are listed on GitHub.", "Ravn sender ingen feilrapporter eller brukstall og ser ikke etter oppdateringer. Nye versjoner står på GitHub.")),
  ])}
</section>
<section class="split">
  <h2>{t("Where everything is", "Hvor alt ligger")}</h2>
  {rows([
    (t("Beside the recording", "Ved siden av opptaket"), t("The transcript, in a file that ends in <code>.ravn</code>. What you export goes where you choose.", "Transkripsjonen, i en fil som slutter på <code>.ravn</code>. Det du eksporterer, havner der du velger.")),
    (t("Among Ravn's own files", "Blant Ravns egne filer"), t("Earlier versions of your transcripts, a list of the files you opened last, and the speech models. Settings shows where. On Linux it is <code>~/.local/share/ravn</code>.", "Tidligere versjoner av transkripsjonene, en liste over filene du åpnet sist, og talemodellene. Innstillinger viser hvor. På Linux er det <code>~/.local/share/ravn</code>.")),
    (t('<span id="voices">Voices</span>', '<span id="voices">Stemmer</span>'), t("Only when you have turned on <b>Remember this voice</b> for a person does Ravn keep the name and numbers that describe the voice. It keeps no sound. The numbers can identify a person, so ask first. They are among Ravn's own files, never in a transcript or an export. <b>Forget</b> in Settings removes them.", "Bare når du har slått på <b>Husk denne stemmen</b> for en person, lagrer Ravn navnet og tall som beskriver stemmen. Lyd lagres ikke. Tallene kan identifisere en person, så spør først. De ligger blant Ravns egne filer, aldri i en transkripsjon eller i noe du eksporterer. <b>Glem</b> i Innstillinger fjerner dem.")),
    (t("When the project ends", "Når prosjektet er slutt"), t("Delete the recording, the <code>.ravn</code> file, what you exported, and the folder with the transcript's name in <code>versions</code> among Ravn's own files. Forget the voices you no longer need. The list of files you opened last keeps the name until twenty others have been opened. Your backups have copies of all this too.", "Slett opptaket, <code>.ravn</code>-filen, det du har eksportert, og mappen med transkripsjonens navn i <code>versions</code> blant Ravns egne filer. Glem stemmene du ikke trenger lenger. Listen over filer du åpnet sist, har navnet til tjue andre er åpnet. Sikkerhetskopiene dine har også kopier av alt dette.")),
  ])}
</section>
<section class="split">
  <h2>{t("Local is not the same as approved", "Lokalt er ikke det samme som godkjent")}</h2>
  <div class="prose">
    <p>{t("That nothing is sent answers one question. Your employer, university or ethics committee may have others: whether the recording may be on this computer at all, whether the disk is encrypted, and what the people you recorded have agreed to.", "At ingenting sendes, svarer på ett spørsmål. Arbeidsgiveren, universitetet eller personvernombudet kan ha flere: om opptaket i det hele tatt får ligge på denne maskinen, om disken er kryptert, og hva de du har tatt opp, har samtykket til.")}</p>
    <p>{t("Ravn cannot answer those for you. Ask before you start.", "Det kan ikke Ravn svare på for deg. Spør før du begynner.")}</p>
    {more(lang, "uni", t("At a university: what to ask first", "Ved et universitet: hva du må spørre om først"))}
    {more(lang, "assess", t("For whoever decides: what Ravn does on a computer", "Til den som avgjør: hva Ravn gjør på en maskin"))}
  </div>
</section>
<section class="split">
  <h2>{t("This website", "Dette nettstedet")}</h2>
  <div class="prose"><p>{t("No cookies, no tracking, and nothing fetched from anywhere else. It is hosted on GitHub Pages, and GitHub sees the IP address of those who visit.", "Ingen informasjonskapsler, ingen sporing, og ingenting hentes fra andre steder. Det ligger på GitHub Pages, og GitHub ser IP-adressen til dem som besøker det.")}</p></div>
</section>""" + closing(lang)


def download(lang):
    t = words(lang)
    not_yet = t("Being made, and we can't say when. Nobody has used it on a computer of their own yet, so there is nothing to download.", "Under arbeid, og vi kan ikke si når. Ingen har brukt den på sin egen maskin ennå, så det er ingenting å laste ned.")
    return page_head(t("Download Ravn", "Last ned Ravn"), t(f"Ravn is free, and ready for Linux. The Mac and Windows versions are still being made. {link(lang, 'others', 'What you can use meanwhile')}.", f"Ravn er gratis og klar for Linux. Versjonene for Mac og Windows er fortsatt under arbeid. {link(lang, 'others', 'Hva du kan bruke i mellomtiden')}.")) + f"""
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
        + t("It installs for you alone and needs no administrator password. Then start Ravn from your applications, or run <code>~/.local/bin/ravn</code>. If this computer lacks something Ravn uses, the script names it, and whoever looks after the computer has to install that.", "Den installerer bare for deg og trenger ikke administratorpassord. Start så Ravn fra programmene dine, eller kjør <code>~/.local/bin/ravn</code>. Mangler maskinen noe Ravn bruker, sier skriptet hva, og det må den som drifter maskinen, installere.")),
    (t("To hear the recordings", "For å høre opptakene"), t(f"Ravn plays the recordings with GStreamer, and needs two of its plug-ins, called good and libav. {a(UBUNTU_HAS, 'A new Ubuntu 24.04')} has good and not libav, which recordings from phones and video meetings need (.m4a and .mp4):", f"Ravn spiller av opptakene med GStreamer, og trenger to av tilleggene til det, som heter good og libav. {a(UBUNTU_HAS, 'En ny Ubuntu 24.04')} har good, men ikke libav, som opptak fra telefoner og videomøter trenger (.m4a og .mp4):")
        + "</p><pre tabindex=\"0\"><code>sudo apt install gstreamer1.0-libav</code></pre><p>"
        + t("On Arch Linux it is <code>sudo pacman -S gst-plugins-good gst-libav</code>. Without them Ravn still writes the text, and tells you that it cannot play the recording.", "På Arch Linux er det <code>sudo pacman -S gst-plugins-good gst-libav</code>. Uten dem skriver Ravn teksten likevel, og sier fra om at den ikke kan spille av opptaket.")),
    (t("Check the file first, if you like", "Kontroller filen først, om du vil"), t("The page on GitHub shows the SHA-256 of the file. Compare it with what <code>sha256sum ravn-linux-x86_64.tar.gz</code> says.", "Siden på GitHub viser SHA-256-summen til filen. Sammenlign den med det <code>sha256sum ravn-linux-x86_64.tar.gz</code> sier.")),
    (t("On Arch Linux", "På Arch Linux"), t(f'<a href="{SOURCE}">The source</a> has a package you build yourself: <code>cd packaging/arch</code>, then <code>makepkg -si</code>.', f'I <a href="{SOURCE}">kildekoden</a> ligger en pakke du bygger selv: <code>cd packaging/arch</code>, så <code>makepkg -si</code>.')),
    (t("To remove it", "Slik fjerner du den"), t("Run <code>~/.local/lib/ravn/uninstall.sh</code>. Your transcripts are left alone, and it says where the speech models and earlier versions are.", "Kjør <code>~/.local/lib/ravn/uninstall.sh</code>. Transkripsjonene får ligge, og den sier hvor talemodellene og de tidligere versjonene er.")),
  ])}
</section>
<section class="split">
  <h2>{t("The first time", "Den første gangen")}</h2>
  {facts([
    (t("Drop a recording or a transcript on the window", "Slipp et opptak eller en transkripsjon i vinduet"), t("For a recording, Ravn asks what language is spoken.", "For et opptak spør Ravn hvilket språk som snakkes.")),
    (t("Say yes to the speech models", "Si ja til talemodellene"), t("They are downloaded once for each language. After that Ravn needs no connection.", "De lastes ned én gang for hvert språk. Etter det trenger ikke Ravn nett.")),
    (t("Start correcting", "Begynn å rette"), t(f'The beginning of the text comes first, and you don\'t have to wait for all of it. The <a href="{url(lang, "guide")}">guide</a> has the keys.', f'Begynnelsen av teksten kommer først, og du trenger ikke vente på alt. Tastene står i <a href="{url(lang, "guide")}">veiledningen</a>.')),
  ])}
</section>
<section class="split">
  <h2>{t("How much it downloads", "Hvor mye som lastes ned")}</h2>
  <div>{rows([
    (t("Norwegian", "Norsk"), t("About 410 MB. The model is NB-Whisper, from the National Library of Norway.", "Rundt 410 MB. Modellen er NB-Whisper, fra Nasjonalbiblioteket.")),
    (t("English and 24 other languages", "Engelsk og 24 andre språk"), t("About 710 MB. The model is NVIDIA's Parakeet, for 25 languages.", "Rundt 710 MB. Modellen er Parakeet fra NVIDIA, for 25 språk.")),
    (t("Norwegian and English together", "Norsk og engelsk sammen"), t("About 1.2 GB, with a small model that hears which language is spoken.", "Rundt 1,2 GB, med en liten modell som hører hvilket språk som snakkes.")),
  ])}
  <p class="fine after">{t('If you have <a href="https://elg.michelli.no/">Elg</a>, Ravn uses the models it already has.', 'Har du <a href="https://elg.michelli.no/no/">Elg</a>, bruker Ravn modellene som alt er der.')}</p></div>
</section>"""


PAGES = {"home": lambda lang: front.home(lang) + closing(lang), "guide": guide, "private": private, "download": download}
for _module in (pages, handbook, known):
    for _page, (_en, _nb, _name, _navn, _title, _about, _tittel, _om, _make) in _module.PAGES.items():
        META["en"][_page], META["nb"][_page] = Page("/" + _en, _name, _title, _about), Page("/" + _nb, _navn, _tittel, _om)
        PAGES[_page] = lambda lang, make=_make, page=_page: make(words(lang), lang) + closing(lang, page)


def missing():
    """GitHub Pages has one page for what is not there, so it speaks both languages."""
    return head("en", "Ravn: there is nothing here", "This page does not exist.", '<meta name="robots" content="noindex">\n') + f"""<body>
<header class="bar"><a class="brand" href="/"><img src="/img/ravn-mark.svg?v={V}" alt="" width="42" height="42"><span>Ravn</span></a></header>
<main id="main"><section class="page-head">
  <div><h1>There is nothing here.</h1><p class="lede">The page has moved, or the address is wrong. <a href="/">To the front page</a></p>
  <p class="lede" lang="nb">Her er det ingenting. Siden er flyttet, eller adressen er feil. <a href="/no/">Til forsiden</a></p></div>
  {locked(words("en"))}
</section></main>
</body>
</html>
"""


# Addresses that pages had before, so that a link to one still leads somewhere.
MOVED = {"no/utskrift-fra-for/": ("nb", "fix")}


def moved(lang, page):
    to, name, t = url(lang, page), META[lang][page].name, words(lang)
    extra = f'<meta name="robots" content="noindex">\n<meta http-equiv="refresh" content="0; url={to}">\n<link rel="canonical" href="{SITE + to}">\n'
    return head(lang, META[lang][page].title, META[lang][page].about, extra) + f"""<body>
<main id="main"><section class="page-head plain">
  <div><h1>{name}</h1><p class="lede">{t("This page has moved.", "Siden er flyttet.")} <a href="{to}">{name}</a></p></div>
</section></main>
</body>
</html>
"""


SET_AS_IT_IS = re.compile(r"(<(?:script|style|code|kbd|pre)\b.*?</(?:script|style|code|kbd|pre)>|<[^>]+>)", re.S)


def typeset(html):
    """Typographic apostrophes in the text, like the quotation marks: not in tags, code, keys or scripts."""
    pieces = SET_AS_IT_IS.split(html)
    return "".join(piece if i % 2 else re.sub(r"(?<=\w)'", "’", piece) for i, piece in enumerate(pieces))


def write(path, text):
    path = os.path.join(ROOT, path)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)


if __name__ == "__main__":
    for lang in META:
        for page, make in PAGES.items():
            write(url(lang, page)[1:] + "index.html", typeset(shell(lang, page, make(lang))))
    for old, (lang, page) in MOVED.items():
        write(old + "index.html", moved(lang, page))
    write("404.html", missing())
    write("CNAME", "ravn.michelli.no\n")
    write("robots.txt", f"User-agent: *\nAllow: /\nSitemap: {SITE}/sitemap.xml\n")
    links = lambda page: "".join(f'<xhtml:link rel="alternate" hreflang="{l}" href="{SITE + url(l, page)}"/>' for l in META)
    write("sitemap.xml", '<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n'
          + "".join(f"<url><loc>{SITE + url(lang, page)}</loc>{links(page)}</url>\n" for lang in META for page in PAGES) + "</urlset>\n")
    print(f"{len(META) * len(PAGES)} pages")
