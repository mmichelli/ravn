"""The pages that go into depth: what brings people here, the handbook, and the honest small print.

Each page is one function that gets `t`, which picks English or Norwegian.  What is said about Ravn has been tried, or
says that it has not.  What is said about the world has a link to where it is from (docs/product has the notes)."""
from parts import CHAPTERS, GITHUB, META, SOURCE, bullets, chapter, facts, keys as k, link, page_head, part, prose, read_on, rows, scene, shot, situation, table

STUDY = "https://arxiv.org/pdf/2503.13031"
WHISPER = "https://arxiv.org/pdf/2402.08021"
OSLOMET = "https://student.oslomet.no/kom-i-gang-med-lydopptak"
OSLOMET_STAFF = "https://ansatt.oslomet.no/en/transkribering"
UIO = "https://www.sv.uio.no/studier/master/iss/Datahandtering/Datahandtering-ved-iss.html"
UIO_BLOG = "https://www.usit.uio.no/om/organisasjon/ffu/dht/aktiviteter/task/task-bloggen/transkribering-kvalforsk.html"
AUTOTEKST = "https://www.uio.no/tjenester/it/lyd-video/autotekst/"
FLORIDA = "https://oral.history.ufl.edu/wp-content/uploads/sites/214/SPOHP-Style-Guide-2016.pdf"
PRESS = "https://freedom.press/digisec/blog/how-secure-are-journalists-favorite-transcription-tools/"
PRESS_AI = "https://freedom.press/digisec/blog/advice-column-should-i-be-concerned-about-ai-transcription-tools/"
NETFLIX = "https://partnerhelp.netflixstudios.com/hc/en-us/articles/217350977-English-USA-Timed-Text-Style-Guide"
NETFLIX_TIME = "https://partnerhelp.netflixstudios.com/hc/en-us/articles/215758617-Timed-Text-Style-Guide-General-Requirements"
BBC = "https://www.bbc.co.uk/accessibility/forproducts/guides/subtitles/"
NVIVO_WIN = "https://help-nv.qsrinternational.com/14/win/Content/files/import-audio-video-transcripts.htm"
NVIVO_MAC = "https://help-nv.qsrinternational.com/14/mac/Content/files/import-audio-video-transcripts.htm"
MAXQDA = "https://www.maxqda.com/help/import/transcripts"
ATLAS = "https://manuals.atlasti.com/Win/en/manual/Transcription/ImportingTranscripts.html"


def a(href, text):
    return f'<a href="{href}">{text}</a>'


# ---- What the drawings show. ----

def talk(t):
    return scene("talk", t("A fox interviews a hare across a microphone. The recorder is on a tree stump, and the raven sits on it and listens.", "En rev intervjuer en hare med en mikrofon mellom seg. Opptakeren står på en stubbe, og ravnen sitter på den og lytter."))


def film(t):
    return scene("film", t("A fox and a hare in front of a film on a sheet, with subtitles. The raven has the best seat, on top of the pole.", "En rev og en hare foran en film på et laken, med undertekster. Ravnen har den beste plassen, øverst på stolpen."))


def long(t):
    return scene("long", t("A raven with a pencil looks after a strip of text that winds over the fell. The first part has a coloured edge: it is checked.", "En ravn med blyant ved en tekst som bukter seg innover fjellet. Den første delen har en farget kant: Den er rettet."))


def books(t):
    return scene("books", t("The raven on a pile of books at a desk, a pencil in its beak and an open book in front of it.", "Ravnen på en stabel bøker ved et skrivebord, med en blyant i nebbet og en oppslått bok foran seg."))


def locked(t):
    return scene("private", t("A raven on the turf roof of a locked storehouse, with the key in its beak. A fox sits below and looks up.", "En ravn på torvtaket til et låst stabbur, med nøkkelen i nebbet. En rev sitter nedenfor og ser opp."))


# ---- What brings you here? ----

def uses(t, lang):
    return page_head(t("What do you have to write out?", "Hva skal du skrive ut?"), t("The recordings differ, and so does what the text is for. Find yours, and start there.", "Opptakene er ulike, og det er det teksten skal brukes til, også. Finn ditt, og begynn der."), talk(t)) + part(
        t("Find your recording", "Finn opptaket ditt"), rows([
            (link(lang, "research", t("Interviews for research", "Intervjuer til forskning")), t("Twelve conversations, a promise of confidentiality, and NVivo waiting.", "Tolv samtaler, et løfte om taushet, og NVivo som venter.")),
            (link(lang, "oral", t("Oral history", "Muntlig historie")), t("Old voices, dialect, and place names nobody has written down before.", "Gamle stemmer, dialekt og stedsnavn ingen har skrevet ned før.")),
            (link(lang, "press", t("An interview for an article", "Et intervju til en sak")), t("One quote, before the deadline, and it has to be what was said.", "Ett sitat før fristen, og det må være det som ble sagt.")),
            (link(lang, "subs", t("A film that needs subtitles", "En film som trenger undertekster")), t("Text on the picture that people have time to read.", "Tekst på bildet som folk rekker å lese.")),
            (link(lang, "hours", t("Something very long", "Noe veldig langt")), t("A hearing, a council meeting, a whole seminar day.", "En høring, et kommunestyremøte, en hel seminardag.")),
            (link(lang, "fix", t("A transcript you already have", "En utskrift du alt har")), t("From Word, Teams, Whisper or a colleague, and it is not quite right.", "Fra Word, Teams, Whisper eller en kollega, og den er ikke helt riktig.")),
        ])) + part(t("When Ravn is the wrong tool", "Når Ravn er feil verktøy"), facts([
            (t("The meeting is happening now", "Møtet er nå"), t(f"Ravn works on recordings and does not make them. {a('https://elg.michelli.no/', 'Elg')} listens along while you talk.", f"Ravn arbeider med ferdige opptak og lager dem ikke selv. {a('https://elg.michelli.no/no/', 'Elg')} lytter mens dere snakker.")),
            (t("You only want the gist", "Du vil bare ha hovedpunktene"), t("Ravn writes no summaries. It is for when the words themselves matter.", "Ravn skriver ingen sammendrag. Den er til for når selve ordene betyr noe.")),
            (t("You want to cut the film", "Du vil klippe filmen"), t("Ravn never changes the recording. Cut first, and write it out afterwards.", "Ravn endrer aldri opptaket. Klipp først, og skriv ut etterpå.")),
            (t("You have a Mac or Windows", "Du har Mac eller Windows"), t(f"Not yet. {link(lang, 'others', 'Others that work today')}.", f"Ikke ennå. {link(lang, 'others', 'Andre som virker i dag')}.")),
        ]))


def research(t, lang):
    return situation(lang, t("Interviews for research", "Intervjuer til forskning"), t("The participants trusted you with what they said. Now it has to become text you can analyse, without the recording going anywhere it shouldn't.", "Deltakerne har betrodd deg noe. Nå skal det bli tekst du kan analysere, uten at opptaket havner et sted det ikke skal være."), talk(t),
        t("“I have twelve interviews, and I promised that nobody else would hear them.”", "«Jeg har tolv intervjuer, og jeg har lovet at ingen andre får høre dem.»"),
        part(t("Before you open the first one", "Før du åpner det første"), facts([
            (t("Ask whether this computer will do", "Spør om maskinen er god nok"), t(f"A voice is personal data. The University of Oslo treats sound recordings as {a(UIO, 'red data')} because somebody may say something sensitive whatever the topic. That Ravn sends nothing does not settle where the file may lie.", f"En stemme er en personopplysning. Universitetet i Oslo regner lydopptak som {a(UIO, 'røde data')}, fordi noen kan si noe sensitivt uansett tema. At Ravn ikke sender noe, avgjør ikke hvor filen får ligge.")),
            (t("Look at which folder it is in", "Se hvilken mappe den ligger i"), t("Ravn saves the text beside the recording. If that folder is copied to a cloud service, the text goes along.", "Ravn lagrer teksten ved siden av opptaket. Blir mappen kopiert til en skytjeneste, blir teksten med dit.")),
            (t("Decide how exact it has to be", "Bestem hvor ordrett det skal være"), t(f"Before the first interview, and the same for all of them. {link(lang, 'exact', 'Three ways to do it')}.", f"Før det første intervjuet, og likt for alle. {link(lang, 'exact', 'Tre måter å gjøre det på')}.")),
        ])) + part(t("From twelve recordings to one analysis", "Fra tolv opptak til én analyse"), rows([
            (t("Let the drafts write themselves", "La utkastene skrive seg selv"), t("Open an interview, say what language it is in, and how many are speaking. You can start correcting at the top while the rest is written.", "Åpne et intervju, si hvilket språk det er på, og hvor mange som snakker. Du kan begynne å rette øverst mens resten blir skrevet.")),
            (t("Listen through every one", "Lytt gjennom hvert av dem"), t(f"This is the work, and it cannot be skipped. {link(lang, 'method', 'How to go about it')}. It is also when you get to know your material.", f"Dette er selve arbeidet, og det kan ikke hoppes over. {link(lang, 'method', 'Slik går du fram')}. Det er også nå du blir kjent med materialet.")),
            (t("Mark what you will come back to", "Marker det du vil tilbake til"), t("Yellow, green and blue, and they come along to Word, NVivo and MAXQDA. Leave the real coding to the program that is made for it.", "Gult, grønt og blått, og fargene blir med til Word, NVivo og MAXQDA. Selve kodingen gjør du i programmet som er laget for det.")),
            (t("Take the names out", "Ta ut navnene"), t(f"Replace them everywhere in one go, but know {link(lang, 'names', 'where else they are')}.", f"Erstatt dem overalt på én gang, men vit {link(lang, 'names', 'hvor de ellers står')}.")),
            (t("Export to your program", "Eksporter til programmet ditt"), t(f"NVivo, MAXQDA and ATLAS.ti each want names and times in a different place. {link(lang, 'analysis', 'What each of them reads')}.", f"NVivo, MAXQDA og ATLAS.ti vil ha navn og tider på hvert sitt sted. {link(lang, 'analysis', 'Hva hvert av dem leser')}.")),
        ])) + part(t("What to write in the method chapter", "Hva du skriver i metodekapitlet"), prose(
            t("Say that a speech model made the first draft, which model it was, that it ran on your own computer, and that you corrected the text against the sound. Say how exact the transcript is, and what you did with pauses and with words you could not hear.", "Skriv at en talemodell laget det første utkastet, hvilken modell det var, at den gikk på din egen maskin, og at du rettet teksten mot lyden. Skriv hvor ordrett utskriften er, og hva du gjorde med pauser og med ord du ikke kunne høre."),
            t(f"For Norwegian the model is NB-Whisper small, for English and the other languages Parakeet TDT 0.6b v3. {link(lang, 'credits', 'Where they are from')}.", f"For norsk er modellen NB-Whisper small, for engelsk og de andre språkene Parakeet TDT 0.6b v3. {link(lang, 'credits', 'Hvor de kommer fra')}."))),
        ["time", "consent", "analysis"])


def oral(t, lang):
    return situation(lang, t("Oral history", "Muntlig historie"), t("Somebody will read this in fifty years. They need the names spelled right, and a way back to the voice.", "Noen skal lese dette om femti år. Da må navnene være riktig skrevet, og det må gå an å finne tilbake til stemmen."), talk(t),
        t("“She is the last one who remembers what they called that skerry.”", "«Hun er den siste som husker hva de kalte det skjæret.»"),
        part(t("What makes these recordings hard", "Det som gjør disse opptakene vanskelige"), facts([
            (t("Names no model knows", "Navn ingen modell kjenner"), t("Farms, boats, skerries and grandparents. Expect every one of them to be wrong the first time, and often in several ways.", "Gårder, båter, skjær og besteforeldre. Regn med at alle er feil første gang, og gjerne på flere måter.")),
            (t("Dialect", "Dialekt"), t("The Norwegian model understands much of it, but writes Bokmål. A word worth keeping has to be typed in by you, the way it was said.", "Den norske modellen forstår mye av den, men skriver bokmål. Et ord som er verdt å ta vare på, må du skrive inn selv, slik det ble sagt.")),
            (t("Old tapes", "Gamle bånd"), t("Hiss, a clock, a voice far from the microphone. Give the model the best copy you have, not one that has been made small for e-mail.", "Sus, en klokke, en stemme langt fra mikrofonen. Gi modellen den beste kopien du har, ikke en som er gjort liten for å sendes på e-post.")),
        ])) + part(t("Working through a conversation", "Slik arbeider du deg gjennom en samtale"), rows([
            (t("Settle the names first", "Avklar navnene først"), t("Listen to the first ten minutes and write a list of people and places. Check them against a map, the parish register, or somebody from there.", "Lytt til de første ti minuttene og lag en liste over folk og steder. Sjekk dem mot et kart, kirkeboka eller noen som er derfra.")),
            (t("Then put them right everywhere", "Rett dem så overalt"), t(f"{k('Ctrl', 'H')} changes a name in all places, and shows words that are spelled almost the same. The University of Florida's guide says the same to its transcribers: {a(FLORIDA, 'correct every occurrence')}.", f"{k('Ctrl', 'H')} retter et navn alle steder og viser ord som er skrevet nesten likt. Veiledningen ved University of Florida sier det samme til sine: {a(FLORIDA, 'Rett navnet hvert sted det står')}.")),
            (t("Keep the times", "Behold tidene"), t("The time in the margin is the way back to the voice. Export with names and times, so that a reader can find the place in the recording.", "Tiden i margen er veien tilbake til stemmen. Eksporter med navn og tider, så leseren kan finne stedet i opptaket.")),
            (t("Let the narrator read it", "La fortelleren lese den"), t("The Word file is easiest to print and write on. They will find the names you got wrong, and perhaps something they want left out.", "Word-filen er enklest å skrive ut og notere på. De finner navnene du har feil, og kanskje noe de ikke vil ha med.")),
        ])) + part(t("What goes in the archive", "Det som skal i arkivet"), prose(
            t("The recording is the source, and the transcript is a way into it. Keep them together, and keep the recording in the best quality you have.", "Opptaket er kilden, og utskriften er en vei inn i den. Ta vare på dem sammen, og på opptaket i den beste kvaliteten du har."),
            t("Do not count on any one program being there in fifty years, Ravn included. Leave a plain text file and a Word file beside the <code>.ravn</code> file.", "Ikke stol på at et bestemt program finnes om femti år, heller ikke Ravn. Legg en ren tekstfil og en Word-fil ved siden av <code>.ravn</code>-filen."))),
        ["record", "exact", "unheard"])


def press(t, lang):
    return situation(lang, t("An interview for an article", "Et intervju til en sak"), t("You don't need all of it perfect. You need to find the place, hear it again, and quote it right.", "Du trenger ikke alt plettfritt. Du må finne stedet, høre det igjen og sitere riktig."), talk(t),
        t("“She said something about the budget, halfway through. What were the exact words?”", "«Hun sa noe om budsjettet midt uti der. Hva var det egentlig hun sa?»"),
        part(t("The short way to a quote", "Den korte veien til et sitat"), rows([
            (t("Find the word", "Finn ordet"), t(f"{k('Ctrl', 'F')} and <i>budget</i>. Or type a time, if you wrote one down: 24:10.", f"{k('Ctrl', 'F')} og <i>budsjett</i>. Eller skriv et tidspunkt, hvis du noterte et: 24:10.")),
            (t("Hear it", "Hør det"), t(f"{k('Ctrl', 'J')} plays from the word. Begin a sentence or two earlier, so you have what the answer was an answer to.", f"{k('Ctrl', 'J')} spiller av fra ordet. Begynn en setning eller to før, så du har med hva svaret var svar på.")),
            (t("Put it right", "Rett det"), t("Only this passage. The draft may have dropped a <i>not</i>, and that is the kind of mistake that ends up in a correction.", "Bare dette stedet. Utkastet kan ha mistet et <i>ikke</i>, og det er slike feil som ender med en rettelse på trykk.")),
            (t("Take it with you", "Ta det med deg"), t(f"Select it and press {k('Ctrl', 'Shift', 'C')}. The name and the time come along, so that the desk can find it too.", f"Marker det og trykk {k('Ctrl', 'Shift', 'C')}. Navnet og tiden blir med, så desken også finner det.")),
        ])) + part(t("When the source must be protected", "Når kilden må vernes"), prose(
            t(f"Freedom of the Press Foundation puts it plainly: to use an online service is {a(PRESS, 'to give a copy of the recording to a company')}. With Ravn the recording and the text stay on your computer.", f"Freedom of the Press Foundation sier det rett ut: Å bruke en nettjeneste er {a(PRESS, 'å gi en kopi av opptaket til et selskap')}. Med Ravn blir opptaket og teksten på maskinen din."),
            t("That still leaves the computer. Encrypt the disk, keep the source's name out of the file name, and remember that Ravn keeps earlier versions of the text until you delete them.", "Da gjenstår maskinen. Krypter disken, hold kildens navn unna filnavnet, og husk at Ravn tar vare på tidligere versjoner av teksten til du sletter dem."),
            t(f"The same organisation asks you to {a(PRESS_AI, 'check quotes against the sound')} whatever tool you use. So do we.", f"De ber deg også om å {a(PRESS_AI, 'sjekke sitater mot lyden')}, uansett verktøy. Det gjør vi også."))),
        ["errors", "exact", "consent"])


def subs(t, lang):
    return situation(lang, t("Subtitles for a film", "Undertekster til en film"), t("What is said has to be on the picture at the right moment, in a form people have time to read.", "Det som blir sagt, må stå på bildet i rett øyeblikk, på en måte folk rekker å lese."), film(t),
        t("“The film is done. It is only the subtitles that are missing.”", "«Filmen er ferdig. Det er bare undertekstene som mangler.»"),
        f'<section class="watch">{shot(lang, "film")}</section>' + part(t("From film to subtitle file", "Fra film til undertekstfil"), rows([
            (t("Drop the film on Ravn", "Slipp filmen på Ravn"), t("The text comes beside the picture, and the subtitle stands on the picture as the file will have it.", "Teksten kommer ved siden av bildet, og underteksten står på bildet slik den blir i filen.")),
            (t("Correct the text, not the subtitles", "Rett teksten, ikke undertekstene"), t("You work in running text. Ravn cuts it into subtitles of at most two lines and 42 characters a line, and prefers to break where a sentence ends.", "Du arbeider i løpende tekst. Ravn deler den i undertekster på høyst to linjer med 42 tegn i hver, og deler helst der en setning slutter.")),
            (t("Move one that covers something", "Flytt en som dekker noe"), t("Drag it to one of nine places on the picture. SRT and VTT files keep the place, but not every player respects it.", "Dra den til en av ni plasser på bildet. SRT- og VTT-filene husker plassen, men ikke alle avspillere bryr seg om den.")),
            (t("Were the times made for another cut?", "Er tidene fra et annet klipp?"), t(f"{k('Ctrl', 'T')} moves them all, or ties them to what you hear.", f"{k('Ctrl', 'T')} flytter alle, eller fester dem til det du hører.")),
            (t("Export", "Eksporter"), t("SRT for most players and editing programs, VTT for the web.", "SRT til de fleste avspillere og redigeringsprogrammer, VTT til nettet.")),
        ])) + part(t("Where Ravn stops", "Der Ravn slutter"), prose(
            t("Ravn does not check reading speed, and does not shorten what people say. When somebody talks fast, the subtitle will be too long to read, and you have to cut words yourself.", "Ravn kontrollerer ikke lesehastighet og forkorter ikke det folk sier. Når noen snakker fort, blir underteksten for lang til å rekke å lese, og da må du stryke ord selv."),
            t(f"For the last finish, frame by frame, or for a broadcaster with a style guide of its own, open the SRT file in {a('https://github.com/SubtitleEdit/subtitleedit', 'Subtitle Edit')}. It is free and made for exactly that.", f"Til den siste finpussen, bilde for bilde, eller for en kanal med egne krav, åpner du SRT-filen i {a('https://github.com/SubtitleEdit/subtitleedit', 'Subtitle Edit')}. Det er gratis og laget for akkurat det."))),
        ["readable", "errors", "method"])


def hours(t, lang):
    return situation(lang, t("Something very long", "Noe veldig langt"), t("A hearing, a council meeting, a whole seminar day. The length should be your only problem, not the program's.", "En høring, et kommunestyremøte, en hel seminardag. Lengden er ille nok om ikke programmet også skal streve med den."), long(t),
        t("“It is six hours long. I can't even scroll in it without Word hanging.”", "«Det varer i seks timer. Word henger bare jeg blar i det.»"),
        part(t("Made for long texts", "Laget for lange tekster"), facts([
            (t("One file, all of it", "Én fil, hele opptaket"), t("No need to cut the recording into parts. Ravn listens in parts by itself, and knows the voices again from one to the next.", "Du trenger ikke dele opptaket. Ravn lytter i deler på egen hånd og kjenner igjen stemmene fra den ene til den neste.")),
            (t("Work while it writes", "Arbeid mens den skriver"), t("The beginning is ready long before the end. What you have typed is never touched by what comes after.", "Begynnelsen er klar lenge før slutten. Det du har skrevet, blir ikke rørt av det som kommer etter.")),
            (t("Stop it and go on", "Stopp og fortsett"), t("Close the lid, or the program. Ravn goes on listening from where it was.", "Lukk lokket, eller programmet. Ravn fortsetter å lytte der den var.")),
            (t("As quick at the end as at the start", "Like rask på slutten som i starten"), t("Only what you see is drawn. We have written and searched in a text of ten hours.", "Bare det du ser, blir tegnet. Vi har skrevet og søkt i en tekst på ti timer.")),
        ])) + part(t("Getting through it", "Slik kommer du gjennom"), rows([
            (t("Do you need all of it?", "Trenger du alt?"), t("Search for the item, the name or the word first. Perhaps forty minutes have to be right, and the rest can stay a draft. Then say so at the top of the text.", "Søk etter saken, navnet eller ordet først. Kanskje er det førti minutter som må være riktige, og resten kan stå som utkast. Skriv i så fall det øverst i teksten.")),
            (t("Take the easy parts faster", "Ta de lette delene fortere"), t(f"{k('Alt', '+')} up to double speed. The voices keep their pitch.", f"{k('Alt', '+')} opptil dobbel fart. Stemmene beholder tonehøyden.")),
            (t("Mark how far you have come", "Merk hvor langt du er kommet"), t(f"{k('Ctrl', 'Enter')} when you stop for the day, and {k('F7')} when you come back.", f"{k('Ctrl', 'Enter')} når du gir deg for dagen, og {k('F7')} når du kommer tilbake.")),
            (t("Name the people early", "Gi folk navn tidlig"), t("Those who speak a lot are easy. In a long meeting with many voices Ravn will sometimes give a turn to the wrong one, so look at the short remarks in particular.", "De som snakker mye, er lette. I et langt møte med mange stemmer gir Ravn av og til en replikk til feil person, så se særlig etter de korte innspillene.")),
        ])) + part(t("What we have not tried", "Det vi ikke har prøvd"), prose(
            t("Our ten hours were put together from read English speech. A real meeting of that length, in a real room and in Norwegian, is still to come. If you have one, start with the first hour.", "De ti timene våre var satt sammen av opplest engelsk. Et virkelig møte av den lengden, i et virkelig rom og på norsk, står igjen. Har du et, så begynn med den første timen."))),
        ["time", "method", "errors"])


def fix(t, lang):
    return situation(lang, t("A transcript you already have", "En utskrift du alt har"), t("Somebody, or something, has written it out. Now it only has to be right.", "Noen, eller noe, har skrevet det ut. Nå må det bare bli riktig."), books(t),
        t("“Teams made a transcript, but it says that Kari said what Ola said.”", "«Teams laget en utskrift, men der står det at Kari sa det Ola sa.»"),
        f'<section class="watch">{shot(lang, "import")}</section>' + part(t("What Ravn can open", "Hva Ravn kan åpne"), table((t("You have", "Du har"), t("What comes along", "Det som blir med")), [
            (t("Word (.docx)", "Word (.docx)"), t("The text, and names and times where they are written in a usual way", "Teksten, og navn og tider når de er skrevet på en vanlig måte")),
            (t("Plain text or Markdown", "Ren tekst eller Markdown"), t("The same: <code>Kari: …</code>, or <code>[00:01:02] Kari: …</code>", "Det samme: <code>Kari: …</code> eller <code>[00:01:02] Kari: …</code>")),
            (t("Subtitles (.srt, .vtt)", "Undertekster (.srt, .vtt)"), t("Text, times and places on the picture, and names from VTT", "Tekst, tider og plass på bildet, og navn fra VTT")),
            (t("Whisper's JSON", "JSON fra Whisper"), t("The text, and the time of each word if it is there", "Teksten, og tiden til hvert ord hvis den er der")),
        ]) + '<p class="fine after">' + t("Save an old .doc or a PDF as .docx or plain text first.", "Lagre en gammel .doc eller en PDF som .docx eller ren tekst først.") + "</p>") + part(t("Then what?", "Og så?"), rows([
            (t("No times in it", "Uten tider"), t("Press <b>Auto-sync</b>. Ravn listens to the recording and finds when each word is said. It changes no letter. If the text and the recording don't belong together, it says so and leaves the text alone.", "Trykk <b>Synkroniser alt</b>. Ravn lytter til opptaket og finner når hvert ord blir sagt. Den endrer ingen bokstav. Hører ikke teksten og opptaket sammen, sier den fra og lar teksten være.")),
            (t("The wrong person", "Feil person"), t(f"{k('Enter')} where the other one starts, and {k('Ctrl', '2')} for speaker 2.", f"{k('Enter')} der den andre begynner, og {k('Ctrl', '2')} for taler 2.")),
            (t("Times that are off", "Tider som ikke stemmer"), t(f"{k('Ctrl', 'T')}, and move them all, or tie them to two places you can hear.", f"{k('Ctrl', 'T')}, og flytt alle, eller fest dem til to steder du kan høre.")),
            (t("A mess", "Et eneste rot"), t("If every other word is wrong, it is quicker to let Ravn write a new draft from the recording. Keep the old one beside it for the names.", "Er annethvert ord feil, går det fortere å la Ravn skrive et nytt utkast fra opptaket. Ha den gamle ved siden av for navnenes skyld.")),
        ])) + part(t("Your own file is left alone", "Din egen fil blir ikke rørt"), prose(t("Ravn saves its work in a <code>.ravn</code> file beside it. When you are done, you export to Word or whatever it came from.", "Ravn lagrer arbeidet i en <code>.ravn</code>-fil ved siden av. Når du er ferdig, eksporterer du til Word eller det den kom fra."))),
        ["errors", "method", "exact"])


# ---- The handbook. ----

def handbook(t, lang):
    about = {
        "record": t("Ten minutes of care that save hours.", "Ti minutters omtanke som sparer timer."),
        "exact": t("Every <i>um</i>, every word, or a text that reads well.", "Hvert <i>eh</i>, hvert ord, eller en tekst som er god å lese."),
        "time": t("What others have measured, and how to find your own number.", "Hva andre har målt, og hvordan du finner ditt eget tall."),
        "method": t("One order to do it in, from the first minute to the last check.", "En rekkefølge å gjøre det i, fra det første minuttet til den siste kontrollen."),
        "errors": t("The mistakes that look like mistakes, and the ones that don't.", "Feilene som ser ut som feil, og de som ikke gjør det."),
        "unheard": t("Unclear words, pauses, laughter and two people at once.", "Utydelige ord, pauser, latter og to som snakker samtidig."),
        "consent": t("What to tell people before you press record.", "Hva du sier til folk før du trykker på opptak."),
        "names": t("All the places a name can hide.", "Alle stedene et navn kan gjemme seg."),
        "readable": t("Length, speed, and where to break a line.", "Lengde, fart og hvor linjen skal deles."),
        "analysis": t("What each program reads, and how to try it.", "Hva hvert program leser, og hvordan du prøver."),
    }
    items = "".join(f'<li><a href="{META[lang][c].url}"><h3>{META[lang][c].name}</h3><p>{about[c]}</p></a></li>' for c in CHAPTERS)
    return page_head(t("From voice to text you can trust", "Fra stemme til tekst du kan stole på"), t("Ten short chapters on writing out a recording, whichever program you use. Read them in order the first time, or go to the one you need.", "Ti korte kapitler om å skrive ut et opptak, uansett hvilket program du bruker. Les dem i rekkefølge første gang, eller gå til det du trenger."), books(t)) + f"""
<section class="split"><h2>{t("The chapters", "Kapitlene")}</h2><ol class="contents">{items}</ol></section>""" + part(t("How it is made", "Slik er den laget"), prose(
        t("What others have found out has a link to where they say so. What has no link is our own advice, and you may know better. If something is wrong, " + a(GITHUB + "/issues", "tell us") + ".", "Det andre har funnet ut, har en lenke til der de sier det. Det som ikke har lenke, er våre egne råd, og du vet kanskje bedre. Er noe feil, så " + a(GITHUB + "/issues", "si fra") + ".")))


def record(t, lang):
    return chapter(lang, "record", t("The best time to correct a transcript is before the recording is made. No model, and no patience, gets back a word that drowned in a coffee grinder.", "Den beste tiden å rette en utskrift på er før opptaket er gjort. Ingen modell, og ingen tålmodighet, får tilbake et ord som druknet i en kaffekvern."), f"""
<h2>{t("Near beats expensive", "Nær slår dyr")}</h2>
<p>{t("The distance from mouth to microphone means more than what the microphone cost. A phone within arm's reach of both of you is better than a fine microphone at the end of the table. Put it on a folded cloth, so that it does not pick up every cup that is set down.", "Avstanden fra munn til mikrofon betyr mer enn hva mikrofonen kostet. En telefon innen armlengdes avstand fra dere begge er bedre enn en fin mikrofon ytterst på bordet. Legg den på en brettet klut, så den ikke fanger opp hver kopp som settes ned.")}</p>
<h2>{t("Listen to the room", "Lytt til rommet")}</h2>
<p>{t("Be quiet for ten seconds before you start. You will hear the fridge, the fan and the road. A small room with curtains and a sofa is better than a large one with bare walls. A café is the worst of all.", "Vær stille i ti sekunder før dere begynner. Da hører du kjøleskapet, viften og veien. Et lite rom med gardiner og sofa er bedre enn et stort med nakne vegger. En kafé er verst av alt.")}</p>
<h2>{t("One at a time", "Én om gangen")}</h2>
<p>{t("When two people speak at once, both are hard to write out, and it is hard to say who said what. Nod instead of saying <i>mm</i>. Wait a second after an answer. That also happens to be when people say the most interesting things.", "Når to snakker samtidig, er begge vanskelige å skrive ut, og det er vanskelig å si hvem som sa hva. Nikk i stedet for å si <i>mm</i>. Vent et sekund etter et svar. Det er gjerne da folk sier det mest interessante også.")}</p>
<h2>{t("Say the names out loud", "Si navnene høyt")}</h2>
<p>{t("Begin with the date, the place and who is there, and let each of them say their own name. Then you know which voice is whose. When a name or a term comes up that you can't spell, ask while the recording is running.", "Begynn med dato, sted og hvem som er til stede, og la alle si sitt eget navn. Da vet du hvilken stemme som er hvem sin. Dukker det opp et navn eller et uttrykk du ikke kan stave, så spør mens opptaket går.")}</p>
<h2>{t("Before you trust it", "Før du stoler på det")}</h2>
""" + bullets([
        t("Record half a minute and listen to it with headphones.", "Ta opp et halvt minutt, og hør på det med hodetelefoner."),
        t("Look at the battery and at how much room is left.", "Se på batteriet og på hvor mye plass som er igjen."),
        t("Turn off notifications and flight-mode the phone.", "Slå av varsler, og sett telefonen i flymodus."),
        t("Use two devices if it can't be done again.", "Bruk to opptakere hvis det ikke kan gjøres om igjen."),
        t("Copy the original afterwards, and leave it as it is. Each time sound is saved again as MP3 it loses a little.", "Kopier originalen etterpå, og la den være som den er. Hver gang lyd lagres på nytt som MP3, mister den litt."),
    ]), [t("Ravn opens what a phone or a recorder makes: MP3, M4A, WAV, FLAC, OGG and more, and film as MP4, MOV or MKV.", "Ravn åpner det en telefon eller en opptaker lager: MP3, M4A, WAV, FLAC, OGG og flere, og film som MP4, MOV eller MKV."),
         t("If you say how many people are speaking, it never finds more voices than that.", "Sier du hvor mange som snakker, finner den aldri flere stemmer enn det.")])


def exact(t, lang):
    return chapter(lang, "exact", t("People don't speak in sentences. How much of that should be on paper depends on what the paper is for, and it has to be decided before you start.", "Folk snakker ikke i setninger. Hvor mye av det som skal på papiret, kommer an på hva papiret skal brukes til, og det må bestemmes før du begynner."), f"""
<h2>{t("The same words, three ways", "De samme ordene på tre måter")}</h2>
""" + table((t("How", "Hvordan"), t("What it looks like", "Slik ser det ut"), t("When", "Når")), [
        (t("Every sound", "Hver lyd"), t("“Yes, no, I mean, we were, um, we were only (pause) fourteen, you know.”", "«Ja, nei, altså, vi var, eh, vi var jo bare (pause) fjorten år, vet du.»"), t("When <i>how</i> it is said is what you study", "Når det er <i>måten</i> det blir sagt på, du studerer")),
        (t("Every word", "Hvert ord"), t("“Yes, no, I mean, we were only fourteen, you know.”", "«Ja, nei, altså, vi var jo bare fjorten år, vet du.»"), t("Most interviews, and what may be used as evidence", "De fleste intervjuer, og det som kan bli brukt som bevis")),
        (t("Easy to read", "Lett å lese"), t("“We were only fourteen.”", "«Vi var bare fjorten år.»"), t("Articles, minutes, books", "Artikler, referater, bøker")),
    ]) + f"""
<h2>{t("What gets lost on the way down", "Det som blir borte på veien ned")}</h2>
<p>{t("The hesitation in the first line may be the point: somebody who gropes for a word, or changes their mind. In the last line you can no longer tell. You can always make an exact text easier to read later. The other way round, you have to listen again.", "Nølingen i den første linjen kan være selve poenget: en som leter etter ordet, eller ombestemmer seg. I den siste linjen ser du det ikke lenger. En ordrett tekst kan du alltid gjøre lettere å lese senere. Den andre veien må du lytte på nytt.")}</p>
<h2>{t("Write down your rule", "Skriv ned regelen din")}</h2>
<p>{t("Half a page is enough, and it saves you from deciding the same thing in interview nine that you decided in interview two:", "En halv side er nok, og den sparer deg for å avgjøre i intervju ni det du alt har avgjort i intervju to:")}</p>
""" + bullets([
        t("Are <i>um</i>, <i>mm</i> and repetitions kept?", "Skal <i>eh</i>, <i>mm</i> og gjentakelser med?"),
        t("Is dialect written as it was said, or in standard spelling?", "Skrives dialekt slik den ble sagt, eller på bokmål eller nynorsk?"),
        t("How are pauses, laughter and unclear words written?", "Hvordan skrives pauser, latter og utydelige ord?"),
        t("How do you write numbers, times and abbreviations?", "Hvordan skriver du tall, klokkeslett og forkortelser?"),
    ]) + f"""
<h2>{t("What a speech model does", "Hva en talemodell gjør")}</h2>
<p>{t(f"It tidies up without being asked. The National Library of Norway says of its own model that it writes {a('https://huggingface.co/NbAiLab/nb-whisper-small', 'written language')}, which may differ from what was said. Hesitations are mostly left out. If you need every sound, you have to put them in yourself, and should ask whether it would be quicker to write the whole thing by hand.", f"Den rydder uten å bli bedt om det. Nasjonalbiblioteket sier om sin egen modell at den skriver {a('https://huggingface.co/NbAiLab/nb-whisper-small', 'skriftspråk')}, og at det kan avvike fra det som ble sagt. Nøling blir stort sett utelatt. Trenger du hver lyd, må du sette dem inn selv, og bør spørre deg om det går fortere å skrive alt for hånd.")}</p>
""", [t("Norwegian comes out in Bokmål, whatever the dialect.", "Norsk kommer ut på bokmål, uansett dialekt."),
      t("What you type stands. Ravn never tidies your words.", "Det du skriver, blir stående. Ravn rydder aldri i ordene dine.")])


def time(t, lang):
    return chapter(lang, "time", t("Longer than you think. But you can find out how long after half an hour, and that is better than finding out in the last week.", "Lengre enn du tror. Men etter en halvtime kan du regne det ut, og det er bedre enn å oppdage det den siste uka."), f"""
<h2>{t("What others have measured", "Hva andre har målt")}</h2>
""" + table((t("For one hour of interview", "For én time intervju"), t("Your time", "Din tid")), [
        (t("Typing it all from scratch", "Skrive alt fra bunnen av"), t("5 to 10 hours", "5 til 10 timer")),
        (t("Correcting a machine's draft", "Rette et utkast fra maskinen"), t("2 hours and 19 minutes", "2 timer og 19 minutter")),
    ]) + f"""
<p>{t(f"Both numbers are from {a(STUDY, 'a study of one doctoral student')} who corrected twelve interviews: 22 hours of work, spread over 19 sittings. In the drafts 17 of every 100 words were wrong. It is one person and one project, not a law of nature.", f"Begge tallene er fra {a(STUDY, 'en studie av én doktorgradsstudent')} som rettet tolv intervjuer: 22 timers arbeid fordelt på 19 økter. I utkastene var 17 av 100 ord feil. Det er én person og ett prosjekt, ingen naturlov.")}</p>
<p>{t(f"It can also go the other way. OsloMet warns its staff that correcting {a(OSLOMET_STAFF, 'may take as long as writing it yourself')}.", f"Det kan også gå den andre veien. OsloMet advarer sine ansatte om at rettingen {a(OSLOMET_STAFF, 'kan ta like lang tid som å skrive det selv')}.")}</p>
<h2>{t("Find your own number", "Finn ditt eget tall")}</h2>
<p>{t("Take ten minutes from the middle of a typical recording, not from the start, where everybody is polite and speaks clearly. Correct them as carefully as you mean to do the rest, and look at the clock. If it took 25 minutes, an hour takes two and a half.", "Ta ti minutter midt i et typisk opptak, ikke fra begynnelsen, der alle er høflige og snakker tydelig. Rett dem like nøye som du har tenkt å gjøre med resten, og se på klokka. Tok det 25 minutter, tar en time to og en halv.")}</p>
<h2>{t("When to start with a blank page", "Når du bør begynne med blanke ark")}</h2>
<p>{t(f"If you change every third word, the draft is in your way. The same goes if you need every sound, or if you want to know the material by heart. Some researchers write by hand on purpose, {a(UIO_BLOG, 'because it brings them closer to the material')}.", f"Retter du hvert tredje ord, står utkastet i veien. Det samme gjelder hvis du trenger hver lyd, eller hvis poenget er å komme tett på materialet. Noen forskere skriver for hånd med vilje, {a(UIO_BLOG, 'fordi det bringer dem nærmere materialet')}.")}</p>
<h2>{t("Shorter sittings, better text", "Kortere økter, bedre tekst")}</h2>
<p>{t("Correcting looks easier than typing, but your eyes read what ought to be there. When you notice that you have read a whole turn without hearing it, mark the place and take a break.", "Å rette ser lettere ut enn å skrive, men øynene leser det som burde ha stått der. Når du merker at du har lest en hel replikk uten å høre den, så merk stedet og ta en pause.")}</p>
""", [t(f"{k('Ctrl', 'Enter')} marks how far you have checked, and {k('F7')} takes you back there.", f"{k('Ctrl', 'Enter')} merker hvor langt du har rettet, og {k('F7')} tar deg tilbake dit."),
      t("We have not measured how much time Ravn saves, so we don't say.", "Vi har ikke målt hvor mye tid Ravn sparer, så det sier vi ikke noe om.")], long(t))


def method(t, lang):
    return chapter(lang, "method", t("There is one way to know that the text is right, and that is to hear every word of it. But the order you do things in decides whether you have to do it twice.", "Det finnes én måte å vite at teksten er riktig på, og det er å høre hvert ord. Men rekkefølgen avgjør om du må gjøre det to ganger."), f"""
<h2>{t("1. Get to know the voices", "1. Bli kjent med stemmene")}</h2>
<p>{t("Listen to the first five minutes without correcting anything. Find out who is who and give them names. Write a list of the names and terms that come up, and find out how they are spelled.", "Lytt til de første fem minuttene uten å rette noe. Finn ut hvem som er hvem, og gi dem navn. Skriv en liste over navn og uttrykk som går igjen, og finn ut hvordan de skrives.")}</p>
<h2>{t("2. Put the names right everywhere", "2. Rett navnene overalt")}</h2>
<p>{t("Do it now, not at the end. Then you don't have to stop at the same name forty times.", "Gjør det nå, ikke til slutt. Da slipper du å stoppe ved det samme navnet førti ganger.")}</p>
<h2>{t("3. Go through with the sound on", "3. Gå gjennom med lyden på")}</h2>
<p>{t("Let it play, and read along. Correct what is wrong without stopping when you can. At a hard place, go back once and then once more, slowly. If you still don't hear it, mark it and go on: three words must not cost you ten minutes.", "La lyden gå, og les med. Rett det som er feil, uten å stoppe når du kan. På et vanskelig sted går du tilbake én gang, og én gang til, sakte. Hører du det fortsatt ikke, så merk det og gå videre: Tre ord må ikke koste deg ti minutter.")}</p>
<h2>{t("4. Go back to what you marked", "4. Gå tilbake til det du merket")}</h2>
<p>{t("Now you know the voice and what they were talking about. Half of the hard places are often easy the next day.", "Nå kjenner du stemmen og vet hva de snakket om. Halvparten av de vanskelige stedene er gjerne lette dagen etter.")}</p>
<h2>{t("5. Read it without the sound", "5. Les den uten lyden")}</h2>
<p>{t("Read as somebody who was not there. Where a sentence makes you stop, listen again. It may be what they said, or it may be a word you let through.", "Les som en som ikke var der. Der en setning får deg til å stoppe, lytter du igjen. Kanskje var det det de sa, og kanskje er det et ord du slapp gjennom.")}</p>
<h2>{t("6. Take three samples", "6. Ta tre stikkprøver")}</h2>
<p>{t("Pick three minutes at random and check them word by word. If you find more than a slip or two, the rest has more as well. Ask somebody else to do it if you can: you no longer hear your own mistakes.", "Velg tre tilfeldige minutter, og kontroller dem ord for ord. Finner du mer enn en glipp eller to, er det flere i resten også. Få en annen til å gjøre det hvis du kan: Dine egne feil hører du ikke lenger.")}</p>
""", [t(f"{k('Tab')} stops, and goes back a second and a half, so that you hear the word again.", f"{k('Tab')} stopper og går halvannet sekund tilbake, så du hører ordet om igjen."),
      t(f"{k('Alt', '−')} slows down and {k('Alt', '←')} goes five seconds back, with your hands on the keys.", f"{k('Alt', '−')} senker farten og {k('Alt', '←')} går fem sekunder tilbake, uten at du slipper tastaturet."),
      t("Mark hard places in a colour, and take the colour away when they are solved.", "Marker vanskelige steder med en farge, og fjern fargen når de er løst.")])


def errors(t, lang):
    return chapter(lang, "errors", t("Some mistakes shout. The dangerous ones are correctly spelled, fit the sentence, and were never said.", "Noen feil roper. De farlige er riktig stavet, passer i setningen, og ble aldri sagt."), f"""
<h2>{t("The ones you see", "De du ser")}</h2>
<p>{t("Names, terms, foreign words and words that sound alike. They look odd on paper, so you stop at them.", "Navn, faguttrykk, fremmedord og ord som høres like ut. De ser rare ut på papiret, så du stopper ved dem.")}</p>
<h2>{t("The ones that turn the meaning round", "De som snur meningen")}</h2>
<p>{t("Small words are said quickly: <i>not</i>, <i>can</i> and <i>can't</i>, <i>fifteen</i> and <i>fifty</i>. The sentence is just as good without them. Listen especially closely to what is denied, and to every number and date.", "Små ord blir sagt fort: <i>ikke</i>, <i>noen</i> og <i>ingen</i>, <i>femten</i> og <i>femti</i>. Setningen er like god uten dem. Lytt ekstra nøye til det som blir benektet, og til hvert tall og hver dato.")}</p>
<h2>{t("The ones nobody said", "De ingen har sagt")}</h2>
<p>{t(f"A speech model can write whole sentences that were never spoken. Researchers who went through recordings from 2023 found it in {a(WHISPER, 'about one in a hundred')}, and a good third of what was made up could do harm. Long pauses seemed to set it off. Many of those recorded had difficulty speaking, and the models have changed, so the number is not yours. The danger is.", f"En talemodell kan skrive hele setninger som aldri ble sagt. Forskere som gikk gjennom opptak fra 2023, fant det i {a(WHISPER, 'omtrent ett av hundre')}, og godt over en tredel av det oppdiktede kunne gjøre skade. Lange pauser så ut til å utløse det. Mange av dem som var tatt opp, hadde vansker med å snakke, og modellene er endret siden, så tallet er ikke ditt. Faren er det.")}</p>
<h2>{t("The ones that are missing", "De som mangler")}</h2>
<p>{t("A remark in the background, the end of a sentence, a short <i>yes</i>. What is not there you cannot see, so this is the best reason to listen to everything and not only to what looks wrong.", "En kommentar i bakgrunnen, slutten av en setning, et kort <i>ja</i>. Det som ikke står der, kan du ikke se, så dette er den beste grunnen til å lytte til alt og ikke bare til det som ser feil ut.")}</p>
<h2>{t("The ones with the wrong name on", "De som har fått feil navn")}</h2>
<p>{t("Most often just where one stops and the other starts: the first words of an answer end up with the one who asked. Short remarks in the middle of somebody else's story also go astray.", "Oftest akkurat der den ene slutter og den andre begynner: De første ordene i svaret havner hos den som spurte. Korte innspill midt i en annens fortelling havner også galt.")}</p>
""", [t(f"In English and other European languages, words the model was unsure of are underlined, and {k('F8')} goes to the next. In Norwegian nothing is marked, because the model doesn't say.", f"På engelsk og andre europeiske språk får ord modellen var usikker på, en strek under seg, og {k('F8')} går til det neste. På norsk er ingenting merket, for modellen sier ikke fra."),
      t("Where Ravn hears speech and gets no words out of it, it writes <code>[…]</code>. Search for it.", "Der Ravn hører tale, men ikke får ord ut av den, skriver den <code>[…]</code>. Søk etter det."),
      t("A word without a line is not a word that is right.", "Et ord uten strek er ikke dermed riktig.")])


def unheard(t, lang):
    return chapter(lang, "unheard", t("Sooner or later you come to a word you can't make out. An honest gap is worth more than a good guess.", "Før eller siden kommer du til et ord du ikke får tak i. Et ærlig hull er mer verdt enn en god gjetning."), f"""
<h2>{t("Before you give up", "Før du gir opp")}</h2>
""" + bullets([
        t("Put on headphones. It is the simplest thing you can do, and helps the most.", "Ta på hodetelefoner. Det er det enkleste du kan gjøre, og det som hjelper mest."),
        t("Listen to the whole sentence, not only the word. Then slowly, then at normal speed again.", "Lytt til hele setningen, ikke bare ordet. Så sakte, så i vanlig fart igjen."),
        t("Look at the picture, if there is one. Lips help.", "Se på bildet, hvis det finnes. Lepper hjelper."),
        t("Go on, and come back tomorrow.", "Gå videre, og kom tilbake i morgen."),
        t("Ask somebody who knows the dialect or the trade, or the person who said it, as long as they are allowed to hear it.", "Spør noen som kan dialekten eller faget, eller den som sa det, så lenge de har lov til å høre opptaket."),
    ]) + f"""
<h2>{t("A set of signs you can use", "Et sett tegn du kan bruke")}</h2>
<p>{t("There is no single standard. What matters is that you use the same signs all the way through, and explain them at the top of the text.", "Det finnes ingen felles standard. Det viktige er at du bruker de samme tegnene hele veien og forklarer dem øverst i teksten.")}</p>
""" + table((t("What you hear", "Det du hører"), t("Write", "Skriv")), [
        (t("Nothing you can make out", "Ingenting du får tak i"), t("<code>[inaudible 33:05]</code>", "<code>[uhørlig 33:05]</code>")),
        (t("Probably this word", "Sannsynligvis dette ordet"), t("<code>[harbour?]</code>", "<code>[havna?]</code>")),
        (t("A pause that means something", "En pause som betyr noe"), "<code>(pause)</code>"),
        (t("Laughter, crying, a door", "Latter, gråt, en dør"), t("<code>[laughs]</code>", "<code>[ler]</code>")),
        (t("Somebody is interrupted", "Noen blir avbrutt"), t("“But then we —”", "«Men så ble vi –»")),
        (t("Two at once", "To samtidig"), t("A turn for each, and <code>[at once]</code> before the second", "En replikk til hver, og <code>[samtidig]</code> foran den andre")),
        (t("Something you have left out", "Noe du har utelatt"), t("<code>[left out: name of the ward]</code>", "<code>[utelatt: navnet på avdelingen]</code>")),
    ]) + f"""
<p>{t("Square brackets say: this is from me, not from the one who speaks. Give the time with what can't be heard, so that others can try too.", "Hakeparentes betyr: Dette er fra meg, ikke fra den som snakker. Skriv tidspunktet ved det som ikke kan høres, så andre også kan prøve.")}</p>
<h2>{t("Never fill the hole", "Fyll aldri hullet")}</h2>
<p>{t("You know what the sentence is about, so your head offers you a word that fits. Then it is no longer their sentence but yours. The question mark is there so that you can write what you think without claiming to know.", "Du vet hva setningen handler om, så hodet ditt byr på et ord som passer. Da er det ikke lenger deres setning, men din. Spørsmålstegnet er der for at du skal kunne skrive det du tror, uten å påstå at du vet det.")}</p>
""", [t(f"{k('Alt', '−')} goes down to half speed, and voices keep their pitch.", f"{k('Alt', '−')} går ned til halv fart, og stemmene beholder tonehøyden."),
      t(f"Search for <code>[</code> with {k('Ctrl', 'F')} to find all the places you left open.", f"Søk etter <code>[</code> med {k('Ctrl', 'F')} for å finne alle stedene du lot stå åpne.")])


def consent(t, lang):
    return chapter(lang, "consent", t("The person you record should know what becomes of their voice. It is easier to explain before than after.", "Den du tar opp, bør vite hva som skjer med stemmen. Det er lettere å forklare før enn etter."), f"""
<h2>{t("A voice is a person", "En stemme er en person")}</h2>
<p>{t(f"A recording can identify somebody even if no name is said. OsloMet tells its students that {a(OSLOMET, 'a voice counts as personal data')}, and that the project must be reported to Sikt before they start. Other institutions have their own rules. Outside Norway, ask your own.", f"Et opptak kan identifisere noen selv om ingen navn blir nevnt. OsloMet sier til studentene at {a(OSLOMET, 'en stemme er en personopplysning')}, og at prosjektet må meldes til Sikt før de begynner. Andre institusjoner har egne regler. Spør der du hører til.")}</p>
<h2>{t("What to tell them", "Hva du bør si")}</h2>
""" + bullets([
        t("Why you are recording, and what the text will be used for", "Hvorfor du tar opp, og hva teksten skal brukes til"),
        t("Who will hear the recording, and who will read the text", "Hvem som får høre opptaket, og hvem som får lese teksten"),
        t("That a computer program writes the first draft, and whether it is on your own computer or with a company", "At et dataprogram skriver det første utkastet, og om det skjer på din egen maskin eller hos et selskap"),
        t("Whether they will be named, and whether they may read it before others do", "Om de blir navngitt, og om de får lese det før andre"),
        t("When the recording will be deleted, and that they can change their mind", "Når opptaket blir slettet, og at de kan ombestemme seg"),
    ]) + f"""
<h2>{t("Keep the promise", "Hold løftet")}</h2>
<p>{t("Most recordings don't leak because of the transcription, but because of where the file is. Look at these:", "De fleste opptak kommer ikke på avveie fordi de blir skrevet ut, men på grunn av hvor filen ligger. Se på dette:")}</p>
""" + bullets([
        t("The phone it was recorded on, which may copy everything to a cloud", "Telefonen det ble tatt opp på, som kanskje kopierer alt til en sky"),
        t("A folder that is shared or synchronised with OneDrive, Dropbox or iCloud", "En mappe som er delt eller synkronisert med OneDrive, Dropbox eller iCloud"),
        t("A disk that is not encrypted, in a laptop that can be left on a train", "En disk som ikke er kryptert, i en bærbar maskin som kan bli glemt på toget"),
        t("Backups, which remember what you have deleted", "Sikkerhetskopier, som husker det du har slettet"),
        t("The file name: <code>interview-kari-nordmann.mp3</code>", "Filnavnet: <code>intervju-kari-nordmann.mp3</code>"),
    ]) + f"""
<p class="fine">{t("This is common sense and not legal advice.", "Dette er folkeskikk og ikke juridisk rådgivning.")}</p>
""", [t(f"Neither sound nor text is sent anywhere. {link(lang, 'private', 'What leaves the computer')}.", f"Verken lyd eller tekst sendes noe sted. {link(lang, 'private', 'Hva som forlater maskinen')}."),
      t("The text is saved beside the recording, so it is as safe as that folder.", "Teksten lagres ved siden av opptaket, så den er like trygg som den mappen."),
      t("Ravn remembers nobody's voice unless you turn it on for that person. Ask them about that separately.", "Ravn husker ingens stemme uten at du slår det på for den personen. Spør dem særskilt om det.")], locked(t))


def names(t, lang):
    return chapter(lang, "names", t("Replacing Kari with “Participant 3” takes a minute. Making sure that nobody recognises Kari takes longer.", "Å bytte ut Kari med «Deltaker 3» tar et minutt. Å sørge for at ingen kjenner igjen Kari, tar lengre tid."), f"""
<h2>{t("Hidden is not the same as gone", "Skjult er ikke det samme som borte")}</h2>
<p>{t("If there is a list somewhere that says who Participant 3 is, the text is <i>pseudonymised</i>, and in the eyes of the law it is still about a person. It is <i>anonymous</i> only when nobody can find their way back, you included. As long as you have the recording, that is not the case.", "Finnes det en liste et sted som sier hvem Deltaker 3 er, er teksten <i>pseudonymisert</i>, og for loven handler den fortsatt om en person. <i>Anonym</i> er den først når ingen kan finne veien tilbake, heller ikke du. Så lenge du har opptaket, er den ikke det.")}</p>
<h2>{t("What gives people away", "Det som røper folk")}</h2>
""" + bullets([
        t("Names of others: children, colleagues, the doctor", "Navn på andre: barn, kolleger, legen"),
        t("Places and workplaces, above all small ones", "Steder og arbeidsplasser, særlig små"),
        t("A title only one person has", "En tittel bare én person har"),
        t("Dates, illnesses, a story that was in the paper", "Datoer, sykdommer, en historie som sto i avisen"),
        t("The way they talk. A rare dialect word can be as good as a signature.", "Måten de snakker på. Et sjeldent dialektord kan være like godt som en underskrift."),
    ]) + f"""
<p>{t("Replace it with something that keeps the meaning: <i>[a town in the north]</i> says more than <i>[place]</i>, and no more than it should.", "Bytt det ut med noe som beholder meningen: <i>[en by i nord]</i> sier mer enn <i>[sted]</i>, og ikke mer enn det skal.")}</p>
<h2>{t("One order to do it in", "En rekkefølge å gjøre det i")}</h2>
<ol class="steps">
<li>{t("Finish correcting first, with the real names. It is hard to check a text against the sound when they say different things.", "Rett ferdig først, med de virkelige navnene. Det er vanskelig å kontrollere en tekst mot lyden når de sier ulike ting.")}</li>
<li>{t("Make the list of who is who, and keep it somewhere else than the text.", "Lag listen over hvem som er hvem, og oppbevar den et annet sted enn teksten.")}</li>
<li>{t("Replace one name at a time, also in the forms <i>Kari's</i> and <i>Kåre and Kari</i>, and nicknames.", "Erstatt ett navn om gangen, også i former som <i>Karis</i>, og kallenavn.")}</li>
<li>{t("Export the text to a new file, and read that file from beginning to end. Searching only finds what you thought of.", "Eksporter teksten til en ny fil, og les den fra begynnelse til slutt. Søk finner bare det du har tenkt på.")}</li>
<li>{t("Look at the name of the file as well.", "Se på navnet på filen også.")}</li>
</ol>
""", [t(f"{k('Ctrl', 'H')} replaces a name everywhere and shows similar spellings. A new name for a speaker is changed on every turn, but not where others say it: search for that too.", f"{k('Ctrl', 'H')} erstatter et navn overalt og viser lignende skrivemåter. Gir du en taler nytt navn, endres det ved hver replikk, men ikke der andre sier det: Søk etter det også."),
      t("<b>Pass on the exported file</b>, never the <code>.ravn</code> file you have worked in.", "<b>Gi fra deg den eksporterte filen</b>, aldri <code>.ravn</code>-filen du har arbeidet i."),
      t(f"Earlier versions still have the names. {link(lang, 'private', 'Where they are')}.", f"Tidligere versjoner har fortsatt navnene. {link(lang, 'private', 'Hvor de ligger')}."),
      t("Ravn does not find names for you.", "Ravn finner ikke navnene for deg.")])


def readable(t, lang):
    return chapter(lang, "readable", t("People read more slowly than others talk, and they would like to see the film as well.", "Folk leser saktere enn andre snakker, og de vil gjerne se filmen også."), f"""
<h2>{t("Numbers to hold on to", "Tall å holde seg til")}</h2>
""" + table(("", t("Common limit", "Vanlig grense"), t("From", "Fra")), [
        (t("Lines at a time", "Linjer om gangen"), t("Two", "To"), a(NETFLIX, "Netflix")),
        (t("Characters in a line", "Tegn i en linje"), "42", a(NETFLIX, "Netflix")),
        (t("Shortest time on screen", "Korteste tid på skjermen"), t("Five sixths of a second", "Fem seksdels sekund"), a(NETFLIX_TIME, "Netflix")),
        (t("Longest time on screen", "Lengste tid på skjermen"), t("Seven seconds", "Sju sekunder"), a(NETFLIX_TIME, "Netflix")),
        (t("Speed", "Fart"), t("160 to 180 words a minute", "160 til 180 ord i minuttet"), a(BBC, "BBC")),
    ]) + f"""
<p>{t("These are for English. If you make subtitles for somebody, ask for their own rules first.", "Dette gjelder engelsk. Lager du undertekster for noen, så spør etter deres egne regler først.")}</p>
<h2>{t("Break where the thought breaks", "Del der tanken deler seg")}</h2>
<p>{t("The eye wants to finish a line with something whole.", "Øyet vil gjerne avslutte en linje med noe helt.")}</p>
""" + table((t("Hard to read", "Tung å lese"), t("Easier", "Lettere")), [
        (t("We went out to the<br>lighthouse in the morning.", "Vi dro ut til det gamle<br>fyret om morgenen."), t("We went out to the lighthouse<br>in the morning.", "Vi dro ut til det gamle fyret<br>om morgenen.")),
    ]) + f"""
<h2>{t("Cut words, not meaning", "Stryk ord, ikke mening")}</h2>
<p>{t("When somebody talks fast, something has to go. Begin with <i>you know</i>, <i>sort of</i> and what is said twice. Keep names, numbers, and the word that the next shot answers to. Do it last, and in a copy, if the text will also be used as a transcript.", "Når noen snakker fort, må noe vekk. Begynn med <i>liksom</i>, <i>på en måte</i> og det som blir sagt to ganger. Behold navn, tall og det ordet som neste klipp svarer på. Gjør det til slutt, og i en kopi, hvis teksten også skal brukes som utskrift.")}</p>
<h2>{t("For those who can't hear", "For dem som ikke hører")}</h2>
<p>{t("Then it is not enough to write what is said. Say who is speaking when it can't be seen, and write the sounds that matter: <code>[the ferry horn]</code>. A new speaker gets a new subtitle.", "Da er det ikke nok å skrive det som blir sagt. Si hvem som snakker når det ikke synes, og skriv lydene som betyr noe: <code>[fergen tuter]</code>. En ny taler får en ny undertekst.")}</p>
""", [t("Ravn cuts the text into at most two lines of 42 characters, from one to seven seconds, and shows them on the picture. A subtitle can be shorter when the next one is close behind.", "Ravn deler teksten i høyst to linjer på 42 tegn, fra ett til sju sekunder, og viser dem på bildet. En undertekst kan bli kortere når den neste kommer tett på."),
      t("It does not check the speed, so look out for those who talk fast.", "Den kontrollerer ikke farten, så følg med på dem som snakker fort.")], film(t))


def analysis(t, lang):
    return chapter(lang, "analysis", t("All three can play the sound from the text, if the times are where they expect them. They don't expect them in the same place.", "Alle tre kan spille av lyden fra teksten, hvis tidene står der de venter dem. De venter dem ikke på samme sted."), f"""
<h2>{t("What each of them reads", "Hva hvert av dem leser")}</h2>
""" + table((t("Program", "Program"), t("What its own help says", "Hva programmets egen hjelp sier"), t("Choose in Ravn", "Velg i Ravn")), [
        (a(NVIVO_WIN, t("NVivo on Windows", "NVivo på Windows")), t("A Word or text file with the time first in each paragraph, or a table with time, speaker and text", "En Word- eller tekstfil med tiden først i hvert avsnitt, eller en tabell med tid, taler og tekst"), t("NVivo on Windows: a table in a .docx", "NVivo på Windows: en tabell i en .docx")),
        (a(NVIVO_MAC, t("NVivo on Mac", "NVivo på Mac")), t("Plain text, with the name, a colon and a space before what is said", "Ren tekst, med navnet, kolon og mellomrom foran det som blir sagt"), t("NVivo on Mac: a .txt without times", "NVivo på Mac: en .txt uten tider")),
        (a(MAXQDA, "MAXQDA"), t("Preferably Word, with the time at the end of each paragraph", "Helst Word, med tiden på slutten av hvert avsnitt"), t("MAXQDA: a .docx with the time last", "MAXQDA: en .docx med tiden sist")),
        (a(ATLAS, "ATLAS.ti"), t("Among others VTT, where it finds the speakers too", "Blant annet VTT, der den også finner talerne"), t("ATLAS.ti: a .vtt with whole turns", "ATLAS.ti: en .vtt med hele replikker")),
    ]) + f"""
<h2>{t("Try one minute first", "Prøv med ett minutt først")}</h2>
<p>{t("Ravn's files follow these instructions, but we have not had the programs to try them in. So don't export twelve interviews on the last day. Do this once, early on:", "Filene fra Ravn følger disse veiledningene, men vi har ikke hatt programmene å prøve dem i. Så ikke eksporter tolv intervjuer den siste dagen. Gjør dette én gang, tidlig:")}</p>
<ol class="steps">
<li>{t("Take a short recording with two people, and export it.", "Ta et kort opptak med to personer, og eksporter det.")}</li>
<li>{t("Import the text, and the recording with it.", "Importer teksten, og opptaket sammen med den.")}</li>
<li>{t("Click a time near the end. Does the right place play?", "Klikk på en tid mot slutten. Spilles riktig sted av?")}</li>
<li>{t("Are the speakers there, with their names?", "Er talerne der, med navn?")}</li>
<li>{t("Look for <i>æ</i>, <i>ø</i>, <i>å</i> and quotation marks.", "Se etter <i>æ</i>, <i>ø</i>, <i>å</i> og anførselstegn.")}</li>
</ol>
<p>{t(f"Does something not work? {a(GITHUB + '/issues', 'Tell us')} which version you have and what happened, and never send us the interview.", f"Er det noe som ikke virker? {a(GITHUB + '/issues', 'Si fra')} hvilken versjon du har og hva som skjedde, men send oss aldri intervjuet.")}</p>
<h2>{t("Finish the text before you code it", "Gjør teksten ferdig før du koder")}</h2>
<p>{t("Once you have begun to code, the text lives in the analysis program. A correction in the transcript does not follow along, and importing again can cost you the codes. So correct first, take the names out next, and import last.", "Når du har begynt å kode, lever teksten i analyseprogrammet. En rettelse i utskriften blir ikke med dit, og importerer du på nytt, kan du miste kodene. Så rett først, ta ut navnene deretter, og importer til slutt.")}</p>
""", [t(f"{k('Ctrl', 'E')}, and choose the program the text is going to.", f"{k('Ctrl', 'E')}, og velg programmet teksten skal til."),
      t("Colours, bold and italics come along to NVivo on Windows and MAXQDA.", "Farger, fet og kursiv blir med til NVivo på Windows og MAXQDA.")])


# ---- Good to know. ----

def languages(t, lang):
    many = t("Bulgarian, Croatian, Czech, Danish, Dutch, English, Estonian, Finnish, French, German, Greek, Hungarian, Italian, Latvian, Lithuanian, Maltese, Polish, Portuguese, Romanian, Russian, Slovak, Slovenian, Spanish, Swedish and Ukrainian", "bulgarsk, dansk, engelsk, estisk, finsk, fransk, gresk, italiensk, kroatisk, latvisk, litauisk, maltesisk, nederlandsk, polsk, portugisisk, rumensk, russisk, slovakisk, slovensk, spansk, svensk, tsjekkisk, tysk, ukrainsk og ungarsk")
    return page_head(t("Norwegian, English, or both at once", "Norsk, engelsk eller begge deler"), t("Ravn has one model for Norwegian and one for 25 other languages. You say what is spoken, and it picks the right one.", "Ravn har én modell for norsk og én for 25 andre språk. Du sier hva som snakkes, og den velger riktig."), talk(t)) + part(t("What it understands", "Hva den forstår"), rows([
        (t("Norwegian", "Norsk"), t("NB-Whisper, from the National Library of Norway. The text comes out in Bokmål.", "NB-Whisper, fra Nasjonalbiblioteket. Teksten kommer ut på bokmål.")),
        (t("25 other languages", "25 andre språk"), t(f"{many}. The model is NVIDIA's Parakeet.", f"{many[0].upper() + many[1:]}. Modellen er Parakeet fra NVIDIA.")),
        (t("Norwegian and English together", "Norsk og engelsk sammen"), t("Ravn listens for which it is, piece by piece. A single English word in a Norwegian sentence is written by the Norwegian model.", "Ravn lytter etter hvilket det er, bit for bit. Et enkelt engelsk ord i en norsk setning blir skrevet av den norske modellen.")),
        (t("Everything else", "Alt annet"), t(f"Not Sami, Icelandic, Arabic, Somali or any other language that isn't on the list. {link(lang, 'fix', 'A transcript made elsewhere')} can be opened and corrected in any of them.", f"Ikke samisk, islandsk, arabisk, somali eller andre språk som ikke står på listen. {link(lang, 'fix', 'En utskrift laget et annet sted')} kan du åpne og rette, uansett språk.")),
    ])) + part(t("Good to know about Norwegian", "Godt å vite om norsk"), facts([
        (t("Dialects", "Dialekter"), t("Many go well and some don't. We have not measured which, so try ten minutes of yours.", "Mange går bra, og noen gjør det ikke. Vi har ikke målt hvilke, så prøv med ti minutter av din.")),
        ("Nynorsk", t("Ravn writes Bokmål. If you need Nynorsk, there is a lot to change, and you may be better off with another program.", "Ravn skriver bokmål. Trenger du nynorsk, blir det mye å endre, og da kan et annet program passe bedre.")),
        (t("No underlined words", "Ingen streker under ord"), t("The Norwegian model does not say what it is unsure of, so you have to listen to everything. You should do that anyway.", "Den norske modellen sier ikke hva den er usikker på, så du må lytte til alt. Det bør du uansett.")),
        (t("Slower than English", "Saktere enn engelsk"), t("The model has more to do for each minute of speech. The beginning still comes first, so you can start.", "Modellen har mer å gjøre for hvert minutt tale. Begynnelsen kommer likevel først, så du kan sette i gang.")),
    ])) + part(t("The app itself", "Selve appen"), prose(t("The menus are in Norwegian and English, and follow the language of your computer.", "Menyene er på norsk og engelsk, og følger språket på maskinen."))) + read_on(lang, ["exact", "errors", "download"])


def questions(t, lang):
    return page_head(t("Questions", "Spørsmål"), t("The ones people ask before they trust a program with a recording.", "De man gjerne stiller før man betror et opptak til et program.")) + part(t("Before you start", "Før du begynner"), rows([
        (t("What does it cost?", "Hva koster det?"), t("Nothing. There is no paid version and no account, and the source is open.", "Ingenting. Det finnes ingen betalt utgave og ingen konto, og kildekoden er åpen.")),
        (t("Does it work on Mac or Windows?", "Virker den på Mac eller Windows?"), t(f"Not yet. Both are being made, but nobody has tried them on their own computer. {link(lang, 'others', 'What you can use meanwhile')}.", f"Ikke ennå. Begge er under arbeid, men ingen har prøvd dem på sin egen maskin. {link(lang, 'others', 'Hva du kan bruke i mellomtiden')}.")),
        (t("Will my computer manage?", "Klarer maskinen min det?"), t("Ravn uses the processor and needs no graphics card. How long it takes depends on the computer, and we have not tried enough of them to give a number. An old one takes hours for a long recording, but you can work meanwhile.", "Ravn bruker prosessoren og trenger ikke skjermkort. Hvor lang tid det tar, kommer an på maskinen, og vi har ikke prøvd nok av dem til å gi et tall. En gammel bruker timer på et langt opptak, men du kan arbeide imens.")),
        (t("How good is the draft?", "Hvor godt er utkastet?"), t(f"Clear speech near the microphone comes out well, and names badly. It always has mistakes. {link(lang, 'errors', 'Which ones to look for')}.", f"Tydelig tale nær mikrofonen blir bra, og navn blir dårlige. Det har alltid feil. {link(lang, 'errors', 'Hvilke du bør se etter')}.")),
    ])) + part(t("The recording", "Opptaket"), rows([
        (t("Is anything sent?", "Blir noe sendt?"), t(f"Neither sound nor text. Ravn goes online to download its speech models, and asks first. {link(lang, 'private', 'More about it')}.", f"Verken lyd eller tekst. Ravn går på nett for å hente talemodellene, og spør først. {link(lang, 'private', 'Mer om det')}.")),
        (t("Am I allowed to use it for my research?", "Har jeg lov til å bruke den i forskningen min?"), t("We can't say. Nothing is sent, which is one part of the answer. Where you work decides the rest.", "Det kan ikke vi si. Ingenting sendes, og det er en del av svaret. Resten avgjøres der du arbeider.")),
        (t("Can it record?", "Kan den ta opp?"), t("No. Use a phone or a recorder, and open the file afterwards.", "Nei. Bruk en telefon eller en opptaker, og åpne filen etterpå.")),
        (t("What if I move the files?", "Hva om jeg flytter filene?"), t("Move the recording and the <code>.ravn</code> file together. If Ravn can't find the recording, it asks where it is, and the text can be corrected in the meantime.", "Flytt opptaket og <code>.ravn</code>-filen sammen. Finner ikke Ravn opptaket, spør den hvor det er, og teksten kan rettes så lenge.")),
    ])) + part(t("The work", "Arbeidet"), rows([
        (t("Can I lose what I have written?", "Kan jeg miste det jeg har skrevet?"), t("Ravn saves as you go, and says so if it can't. An earlier version is kept for each hour you work, up to forty. Take backups all the same.", "Ravn lagrer underveis og sier fra hvis den ikke får det til. En tidligere versjon tas vare på for hver time du arbeider, opptil førti. Ta sikkerhetskopi likevel.")),
        (t("Can two people work on the same text?", "Kan to arbeide i samme tekst?"), t("Not at the same time. Pass on the recording and the <code>.ravn</code> file, and the other one carries on where you stopped.", "Ikke samtidig. Gi fra deg opptaket og <code>.ravn</code>-filen, så fortsetter den andre der du slapp.")),
        (t("Does it take a foot pedal?", "Kan jeg bruke fotpedal?"), t("There is nothing made for pedals. One that sends key presses should work, since every key can be changed, but we have not tried.", "Det er ikke laget noe eget for pedaler. En som sender tastetrykk, burde virke, siden alle taster kan endres, men vi har ikke prøvd.")),
        (t("Will it make a summary?", "Lager den sammendrag?"), t("No. Ravn writes down what was said and leaves the thinking to you.", "Nei. Ravn skriver ned det som ble sagt, og overlater tenkingen til deg.")),
        (t("Something is wrong. Where do I say so?", "Noe er feil. Hvor sier jeg fra?"), t(f"{a(GITHUB + '/issues', 'On GitHub')}. Everybody can read it, so don't attach a recording or a text that isn't yours to share.", f"{a(GITHUB + '/issues', 'På GitHub')}. Alle kan lese det, så ikke legg ved opptak eller tekst du ikke har lov til å dele.")),
    ]))


def limits(t, lang):
    return page_head(t("What Ravn can't do", "Hva Ravn ikke kan"), t("So that you find out here, and not in the middle of interview seven.", "Så du oppdager det her, og ikke midt i intervju sju."), locked(t)) + part(t("Three things to know first", "Tre ting du bør vite først"), facts([
        (t("The draft is wrong in places", "Utkastet har feil"), t("Also where nothing is marked. It can leave words out, and write something nobody said. You are the one who vouches for the text.", "Også der ingenting er merket. Det kan utelate ord og skrive noe ingen har sagt. Det er du som står inne for teksten.")),
        (t("It is new", "Den er ny"), t("The first version came in December 2026, and few have used it. Keep the recording and a backup, as you would with any tool.", "Den første versjonen kom i desember 2026, og få har brukt den. Ta vare på opptaket og en sikkerhetskopi, som du ville gjort med ethvert verktøy.")),
        (t("It only runs on Linux", "Den går bare på Linux"), t("Mac and Windows are being made.", "Mac og Windows er under arbeid.")),
    ])) + part(t("What it doesn't do", "Det den ikke gjør"), rows([
        (t("Hear two at once", "Høre to samtidig"), t("When people talk over each other, one of them usually disappears.", "Når folk snakker i munnen på hverandre, blir gjerne den ene borte.")),
        (t("Know who somebody is", "Vite hvem noen er"), t("It tells voices apart and numbers them. Voices that are alike can become one, and one voice can become two. You put that right by giving them names.", "Den skiller stemmer og gir dem nummer. Stemmer som ligner, kan bli til én, og én stemme kan bli til to. Det retter du ved å gi dem navn.")),
        (t("Learn your names beforehand", "Lære navnene på forhånd"), t("There is nowhere to enter a list of names. You correct them afterwards, all at once.", "Du kan ikke legge inn en navneliste. Du retter dem etterpå, alle på én gang.")),
        (t("Write every sound", "Skrive hver lyd"), t("Hesitation, laughter and pauses are mostly left out of the draft.", "Nøling, latter og pauser er stort sett ikke med i utkastet.")),
        (t("Find names to remove", "Finne navn som skal ut"), t("It replaces those you search for, and no others.", "Den erstatter dem du søker etter, og ingen andre.")),
        (t("Check how fast a subtitle must be read", "Kontrollere hvor fort en undertekst må leses"), t("It minds the length of the lines, not the speed.", "Den passer på lengden på linjene, ikke farten.")),
        (t("Record, cut, summarise or translate", "Ta opp, klippe, oppsummere eller oversette"), t("Others do that, and Ravn is not going to.", "Det gjør andre, og Ravn kommer ikke til å gjøre det.")),
    ])) + part(t("What we have not been able to try", "Det vi ikke har fått prøvd"), rows([
        ("NVivo, MAXQDA, ATLAS.ti", t("The files follow their instructions. We don't have the programs.", "Filene følger veiledningene deres. Vi har ikke programmene.")),
        (t("A real meeting of many hours", "Et virkelig møte på mange timer"), t("Ten hours of read speech, yes. Ten hours in a council chamber, no.", "Ti timer opplest tale, ja. Ti timer i en kommunestyresal, nei.")),
        (t("Screen readers", "Skjermlesere"), t("The text is an ordinary text field and everything can be reached from the keyboard, but nobody who uses a screen reader has tried it. We would like to hear from you.", "Teksten er et vanlig tekstfelt, og alt kan nås fra tastaturet, men ingen som bruker skjermleser, har prøvd. Vi hører gjerne fra deg.")),
        (t("How much time it saves", "Hvor mye tid den sparer"), t("We hope it is a good deal. We have not measured it.", "Vi håper det er en del. Vi har ikke målt det.")),
    ])) + read_on(lang, ["others", "errors", "questions"])


def others(t, lang):
    return page_head(t("Ravn and the others", "Ravn og de andre"), t("There are many good programs for this, and several are free and work on your own computer. Here is when we would choose something else.", "Det finnes mange gode programmer til dette, og flere er gratis og går på din egen maskin. Her er når vi ville valgt noe annet."), books(t)) + part(t("Choose something else when", "Velg noe annet når"), rows([
        (t("You have a Mac or Windows today", "Du har Mac eller Windows i dag"), t(f"{a('https://github.com/thewh1teagle/vibe', 'Vibe')} is free, runs on your own computer on Linux, Mac and Windows, tells speakers apart and has an editor. {a('https://github.com/chidiwilliams/buzz', 'Buzz')} is another.", f"{a('https://github.com/thewh1teagle/vibe', 'Vibe')} er gratis, går på din egen maskin på Linux, Mac og Windows, skiller talere og har en editor. {a('https://github.com/chidiwilliams/buzz', 'Buzz')} er en annen.")),
        (t("You do qualitative research and want a tool made for it", "Du driver kvalitativ forskning og vil ha noe laget for det"), t(f"{a('https://github.com/kaixxx/noScribe', 'noScribe')} is made by and for researchers, is free and local, and knows about 60 languages.", f"{a('https://github.com/kaixxx/noScribe', 'noScribe')} er laget for forskere, er gratis og lokalt, og kan rundt 60 språk.")),
        (t("Your university has a service", "Universitetet ditt har en tjeneste"), t(f"Then it has also decided what may be put there. The University of Oslo has {a(AUTOTEKST, 'Autotekst')}, on its own servers and with NB-Whisper. You can correct the file from there in Ravn.", f"Da har de også avgjort hva som får ligge der. Universitetet i Oslo har {a(AUTOTEKST, 'Autotekst')}, på egne tjenere og med NB-Whisper. Filen derfra kan du rette i Ravn.")),
        (t("Subtitles are your trade", "Du lever av undertekster"), t(f"{a('https://github.com/SubtitleEdit/subtitleedit', 'Subtitle Edit')} has all the fine control Ravn lacks.", f"{a('https://github.com/SubtitleEdit/subtitleedit', 'Subtitle Edit')} har all finjusteringen Ravn mangler.")),
        (t("You want to cut film by cutting text", "Du vil klippe film ved å klippe i teksten"), t(f"{a('https://www.descript.com/', 'Descript')} does that. It is a paid service, and the recording is uploaded.", f"Det gjør {a('https://www.descript.com/', 'Descript')}. Det er en betalt tjeneste, og opptaket lastes opp.")),
        (t("Several must work at the same time", "Flere må arbeide samtidig"), t("Then you need a service on the web, and an agreement about the recordings.", "Da trenger dere en tjeneste på nettet, og en avtale om opptakene.")),
        (t("It has to be right, and you have no time", "Det må være riktig, og du har ikke tid"), t("Pay a person who does this for a living. Make an agreement about confidentiality first.", "Betal et menneske som lever av det. Lag en avtale om taushet først.")),
    ])) + part(t("Choose Ravn when", "Velg Ravn når"), facts([
        (t("The correcting is what takes time", "Det er rettingen som tar tid"), t("Ravn is an editor first. Everything is on the keys, and the sound doesn't stop because you type.", "Ravn er først og fremst laget for å rette i. Alt ligger på tastene, og lyden stopper ikke fordi du skriver.")),
        (t("The recording is long", "Opptaket er langt"), t("Hours in one file, without cutting it up.", "Flere timer i én fil, uten å dele den opp.")),
        (t("It is in Norwegian, and you use Linux", "Det er på norsk, og du bruker Linux"), t("With the National Library's model built in, and menus in Norwegian.", "Med modellen fra Nasjonalbiblioteket innebygd, og menyer på norsk.")),
    ])) + part(t("What this is built on", "Hva dette bygger på"), prose(t("What the others say about themselves on their own pages in December 2026. We have not timed them against each other, and they change often. Is something out of date? " + a(GITHUB + "/issues", "Tell us") + ".", "Hva de andre skriver om seg selv på sine egne sider i desember 2026. Vi har ikke prøvd dem mot hverandre på tid, og de endrer seg ofte. Er noe utdatert? " + a(GITHUB + "/issues", "Si fra") + "."))) + read_on(lang, ["limits", "uses", "download"])


def credits(t, lang):
    same = t("Changed by us: made smaller, and in another file format", "Endret av oss: gjort mindre, og i et annet filformat")
    return page_head(t("Thanks to", "Takk til"), t("Ravn is a small program on top of other people's large work.", "Ravn er et lite program oppå andres store arbeid.")) + part(t("The speech models", "Talemodellene"), table((t("Model", "Modell"), t("From", "Fra"), t("For", "Til"), t("Licence", "Lisens")), [
        (a("https://huggingface.co/NbAiLab/nb-whisper-small", "NB-Whisper small"), t("National Library of Norway", "Nasjonalbiblioteket"), t("Norwegian", "Norsk") + f'<br><span class="fine">{same}</span>', "Apache 2.0"),
        (a("https://huggingface.co/nvidia/parakeet-tdt-0.6b-v3", "Parakeet TDT 0.6b v3"), "NVIDIA", t("25 other languages", "25 andre språk"), "CC BY 4.0"),
        ("Whisper tiny", "OpenAI", t("Which language is spoken", "Hvilket språk som snakkes"), "MIT"),
        ("Segmentation 3.0", "pyannote", t("When the voice changes", "Når stemmen skifter"), "MIT"),
        ("CAM++", "WeSpeaker", t("Which voice it is", "Hvilken stemme det er"), "CC BY 4.0"),
        ("Silero VAD", "Silero", t("When somebody is speaking", "Når noen snakker"), "MIT"),
    ])) + part(t("The rest", "Resten"), prose(
        t(f"{a('https://github.com/k2-fsa/sherpa-onnx', 'sherpa-onnx')} and ONNX Runtime run the models. Symphonia and libopus read the sound. GTK, libadwaita and GStreamer are the window and the player on Linux. The headings are set in Space Grotesk and the text on this site in Inter.", f"{a('https://github.com/k2-fsa/sherpa-onnx', 'sherpa-onnx')} og ONNX Runtime kjører modellene. Symphonia og libopus leser lyden. GTK, libadwaita og GStreamer er vinduet og avspilleren på Linux. Overskriftene er satt i Space Grotesk og teksten på nettstedet i Inter."),
        t(f"The licences are in {a(SOURCE + '/blob/main/THIRD-PARTY.md', 'the source')}.", f"Lisensene ligger i {a(SOURCE + '/blob/main/THIRD-PARTY.md', 'kildekoden')}."))) + part(t("The family", "Familien"), prose(
        t(f"{a('https://elg.michelli.no/', 'Elg')} takes notes in meetings, and {a('https://ekorn.michelli.no/en/', 'Ekorn')} keeps the books for holding companies. Ravn has borrowed a good deal from both.", f"{a('https://elg.michelli.no/no/', 'Elg')} tar notater i møter, og {a('https://ekorn.michelli.no/', 'Ekorn')} fører regnskapet for holdingselskaper. Ravn har lånt mye av begge.")))


def terms(t, lang):
    return page_head(t("Terms", "Vilkår"), t("Short, because there is no company, no account and no payment.", "Korte, for det er ikke noe selskap, ingen konto og ingen betaling.")) + part(t("The licence", "Lisensen"), prose(t(f"Ravn is free and open source under {a(SOURCE + '/blob/main/LICENSE', 'the MIT licence')}. You may use it for anything, at work too, change it and pass it on. The speech models have {link(lang, 'credits', 'licences of their own')}.", f"Ravn er gratis og har åpen kildekode under {a(SOURCE + '/blob/main/LICENSE', 'MIT-lisensen')}. Du kan bruke den til hva du vil, også på jobb, endre den og gi den videre. Talemodellene har {link(lang, 'credits', 'egne lisenser')}."))) + part(t("No guarantee", "Ingen garanti"), prose(t("Ravn comes as it is, without any warranty. The draft has mistakes. If a text is to be used in court, in a patient's record or in print, somebody has to check it against the recording.", "Ravn leveres som den er, uten noen form for garanti. Utkastet har feil. Skal teksten brukes i en rettssal, i en pasientjournal eller på trykk, må noen kontrollere den mot opptaket."))) + part(t("Your responsibility", "Ditt ansvar"), prose(t(f"You see to it that you are allowed to record, to write it out, and to keep it where you keep it. {link(lang, 'consent', 'What to think about')}.", f"Du sørger for at du har lov til å ta opp, skrive ut og oppbevare det der du gjør det. {link(lang, 'consent', 'Hva du bør tenke på')}."))) + part(t("Your files", "Filene dine"), prose(t(f"They are yours, and are never sent to us. {link(lang, 'private', 'Where everything is')}.", f"De er dine og blir aldri sendt til oss. {link(lang, 'private', 'Hvor alt ligger')}.")))


# name: (address in English, in Norwegian, short name, its Norwegian, title and description in both, the page)
PAGES = {
    "uses": ("use-cases/", "no/bruk/", "Uses", "Bruk", "What people write out with Ravn", "Interviews for research, oral history, journalism, subtitles, long meetings, or a transcript that needs putting right. Find your recording and start there.", "Hva folk skriver ut med Ravn", "Forskningsintervjuer, muntlig historie, journalistikk, undertekster, lange møter, eller en utskrift som må rettes. Finn opptaket ditt, og begynn der.", uses),
    "research": ("research-interviews/", "no/forskningsintervjuer/", "Interviews for research", "Intervjuer til forskning", "Transcribe research interviews on your own computer", "From twelve recordings to one analysis: confidentiality, listening through, taking names out, and files for NVivo, MAXQDA and ATLAS.ti.", "Transkriber forskningsintervjuer på din egen maskin", "Fra tolv opptak til én analyse: taushet, gjennomlytting, navn som skal ut, og filer til NVivo, MAXQDA og ATLAS.ti.", research),
    "oral": ("oral-history/", "no/muntlig-historie/", "Oral history", "Muntlig historie", "Transcribe oral history: names, dialect and old tapes", "How to write out a conversation somebody will read in fifty years: place names, dialect, times that lead back to the voice, and what to archive.", "Skriv ut muntlig historie: navn, dialekt og gamle bånd", "Slik skriver du ut en samtale noen skal lese om femti år: stedsnavn, dialekt, tider som fører tilbake til stemmen, og hva som skal i arkivet.", oral),
    "press": ("journalism/", "no/journalistikk/", "An interview for an article", "Et intervju til en sak", "Find and check a quote in an interview", "Find the place in the recording, hear it again, and quote it right, with the name and the time. The recording stays on your computer.", "Finn og sjekk et sitat i et intervju", "Finn stedet i opptaket, hør det igjen og siter riktig, med navn og tid. Opptaket blir på maskinen din.", press),
    "subs": ("subtitles/", "no/undertekster/", "Subtitles for a film", "Undertekster til en film", "Make subtitles for a film: SRT and VTT", "Correct running text, see the subtitle on the picture, move it, and export SRT or VTT. And when to use another program.", "Lag undertekster til en film: SRT og VTT", "Rett løpende tekst, se underteksten på bildet, flytt den, og eksporter SRT eller VTT. Og når du bør bruke et annet program.", subs),
    "hours": ("long-recordings/", "no/lange-opptak/", "Something very long", "Noe veldig langt", "Transcribe a recording of many hours", "Hearings, council meetings and seminar days in one file: work while it writes, stop and go on, and keep track of how far you have checked.", "Skriv ut et opptak på mange timer", "Høringer, kommunestyremøter og seminardager i én fil: Arbeid mens den skriver, stopp og fortsett, og hold rede på hvor langt du har rettet.", hours),
    "fix": ("existing-transcripts/", "no/utskrift-fra-for/", "A transcript you already have", "En utskrift du alt har", "Correct a transcript from Word, Teams or Whisper", "Open Word, text, subtitles or Whisper's JSON with the recording, find the time of each word, and put the text and the speakers right.", "Rett en utskrift fra Word, Teams eller Whisper", "Åpne Word, tekst, undertekster eller JSON fra Whisper sammen med opptaket, finn tiden til hvert ord, og rett teksten og talerne.", fix),
    "handbook": ("handbook/", "no/handbok/", "Handbook", "Håndbok", "How to transcribe an interview: a handbook in ten chapters", "From the recording to a text you can trust: how exact, how long it takes, how to listen through, what a speech model gets wrong, consent and names.", "Slik transkriberer du et intervju: en håndbok i ti kapitler", "Fra opptaket til en tekst du kan stole på: hvor ordrett, hvor lang tid, gjennomlyttingen, feilene en talemodell gjør, samtykke og navn.", handbook),
    "record": ("handbook/recording/", "no/handbok/opptaket/", "Record so that it can be written out", "Ta opp så det kan skrives ut", "How to record an interview that is easy to transcribe", "Where to put the microphone, which room to choose, and what to say first. Ten minutes of care that save hours of correcting.", "Slik tar du opp et intervju som er lett å skrive ut", "Hvor mikrofonen skal stå, hvilket rom du velger, og hva du sier først. Ti minutters omtanke som sparer timer med retting.", record),
    "exact": ("handbook/how-exact/", "no/handbok/hvor-ordrett/", "How exact should it be?", "Hvor ordrett skal det være?", "Verbatim or easy to read? How exact a transcript should be", "Every sound, every word, or a text that reads well: the same sentence in three ways, and how to choose before you start.", "Ordrett eller lett å lese? Hvor nøyaktig en utskrift skal være", "Hver lyd, hvert ord eller en tekst som er god å lese: den samme setningen på tre måter, og hvordan du velger før du begynner.", exact),
    "time": ("handbook/how-long/", "no/handbok/hvor-lang-tid/", "How long does it take?", "Hvor lang tid tar det?", "How long does it take to transcribe an hour of interview?", "Five to ten hours from scratch, a little over two from a machine's draft, in one study. How to find your own number in half an hour.", "Hvor lang tid tar det å transkribere en time intervju?", "Fem til ti timer fra bunnen av, litt over to fra et maskinutkast, i én studie. Slik finner du ditt eget tall på en halvtime.", time),
    "method": ("handbook/listening-through/", "no/handbok/gjennomlyttingen/", "Listening through", "Gjennomlyttingen", "How to check a transcript against the recording", "Six steps from the first five minutes to the last sample, in an order that saves you from doing it twice.", "Slik kontrollerer du en utskrift mot opptaket", "Seks steg fra de første fem minuttene til den siste stikkprøven, i en rekkefølge som sparer deg for å gjøre det to ganger.", method),
    "errors": ("handbook/what-the-model-gets-wrong/", "no/handbok/feilene-modellen-gjor/", "What the model gets wrong", "Feilene modellen gjør", "Mistakes speech recognition makes, and how to find them", "Names, a lost “not”, missing words, the wrong speaker, and sentences nobody said. Which mistakes you see, and which you have to hear.", "Feil talegjenkjenning gjør, og hvordan du finner dem", "Navn, et «ikke» som er borte, ord som mangler, feil taler og setninger ingen har sagt. Hvilke feil du ser, og hvilke du må høre.", errors),
    "unheard": ("handbook/what-cannot-be-heard/", "no/handbok/det-som-ikke-kan-hores/", "What can't be heard", "Det som ikke kan høres", "Inaudible words, pauses and laughter in a transcript", "What to try before you give up, and a set of signs for unclear words, pauses, laughter and two people speaking at once.", "Uhørlige ord, pauser og latter i en utskrift", "Hva du kan prøve før du gir opp, og et sett tegn for utydelige ord, pauser, latter og to som snakker samtidig.", unheard),
    "consent": ("handbook/consent/", "no/handbok/samtykke/", "Before you press record", "Før du trykker på opptak", "Consent and confidentiality when you record an interview", "What to tell the person you record, and where recordings go astray: phones, shared folders, backups and file names.", "Samtykke og taushet når du tar opp et intervju", "Hva du bør si til den du tar opp, og hvor opptak kommer på avveie: telefoner, delte mapper, sikkerhetskopier og filnavn.", consent),
    "names": ("handbook/taking-names-out/", "no/handbok/ta-ut-navnene/", "Taking the names out", "Å ta ut navnene", "How to anonymise a transcript", "Pseudonymised is not anonymous. What gives people away, an order to do it in, and the places where the names are still left.", "Slik anonymiserer du en utskrift", "Pseudonymisert er ikke anonymt. Hva som røper folk, en rekkefølge å gjøre det i, og stedene der navnene fortsatt står.", names),
    "readable": ("handbook/readable-subtitles/", "no/handbok/undertekster-som-kan-leses/", "Subtitles people have time to read", "Undertekster folk rekker å lese", "Subtitle length, speed and line breaks", "Two lines, 42 characters, one to seven seconds: the usual limits and where they are from, where to break a line, and what to cut.", "Lengde, fart og linjedeling i undertekster", "To linjer, 42 tegn, ett til sju sekunder: de vanlige grensene og hvor de kommer fra, hvor linjen skal deles, og hva du kan stryke.", readable),
    "analysis": ("handbook/nvivo-maxqda-atlas-ti/", "no/handbok/nvivo-maxqda-atlas-ti/", "On to NVivo, MAXQDA or ATLAS.ti", "Videre til NVivo, MAXQDA eller ATLAS.ti", "Import a transcript in NVivo, MAXQDA or ATLAS.ti", "Where each program wants names and times, how to try it with one minute first, and why the text must be finished before you code.", "Importer en utskrift i NVivo, MAXQDA eller ATLAS.ti", "Hvor hvert program vil ha navn og tider, hvordan du prøver med ett minutt først, og hvorfor teksten må være ferdig før du koder.", analysis),
    "languages": ("languages/", "no/sprak/", "Languages", "Språk", "Transcribe Norwegian, English and 24 other languages", "Which languages Ravn writes down, how it handles Norwegian and English together, dialects and Nynorsk, and what it doesn't know.", "Transkriber norsk, engelsk og 24 andre språk", "Hvilke språk Ravn skriver ned, hvordan den takler norsk og engelsk sammen, dialekter og nynorsk, og hva den ikke kan.", languages),
    "questions": ("questions/", "no/sporsmal/", "Questions", "Spørsmål", "Questions about Ravn", "Price, Mac and Windows, how good the draft is, whether anything is sent, what happens if you move the files, and foot pedals.", "Spørsmål om Ravn", "Pris, Mac og Windows, hvor godt utkastet er, om noe blir sendt, hva som skjer hvis du flytter filene, og fotpedaler.", questions),
    "limits": ("limits/", "no/grenser/", "What it can't do", "Hva den ikke kan", "What Ravn can't do", "The mistakes in the draft, what Ravn doesn't do, and what we have not been able to try yet. Read it before you rely on it.", "Hva Ravn ikke kan", "Feilene i utkastet, det Ravn ikke gjør, og det vi ikke har fått prøvd ennå. Les dette før du stoler på den.", limits),
    "others": ("alternatives/", "no/alternativer/", "Ravn and the others", "Ravn og de andre", "Alternatives to Ravn for transcribing recordings", "Vibe, noScribe, Buzz, Subtitle Edit, Descript, the university's own service, or a person: when we would choose something else.", "Alternativer til Ravn for å transkribere opptak", "Vibe, noScribe, Buzz, Subtitle Edit, Descript, universitetets egen tjeneste eller et menneske: når vi ville valgt noe annet.", others),
    "credits": ("credits/", "no/takk/", "Thanks to", "Takk til", "What Ravn is built on", "The speech models, libraries and typefaces Ravn is built on, who made them, and their licences.", "Hva Ravn bygger på", "Talemodellene, bibliotekene og skriftene Ravn bygger på, hvem som har laget dem, og lisensene deres.", credits),
    "terms": ("terms/", "no/vilkar/", "Terms", "Vilkår", "Terms for using Ravn", "The MIT licence, no guarantee, your responsibility for the recording, and that your files are yours.", "Vilkår for å bruke Ravn", "MIT-lisensen, ingen garanti, ditt ansvar for opptaket, og at filene dine er dine.", terms),
}
