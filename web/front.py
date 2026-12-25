"""The front page.  After the opening it follows the jobs people come with, in the order that they matter
(docs/product/jobs.md): correct while listening, names, confidentiality, another day, and the next program."""
from parts import FOR, alts, facts, link, locked, more, rows, scene, shot, url, words


def home(lang):
    t, alt = words(lang), alts(lang)
    return f"""<section class="hero">
  <div>
    <h1>{t("Correct the text while you listen.", "Rett teksten mens du lytter.")}</h1>
    <p class="lede">{t("You have a long recording, and what goes on paper has to be right. Ravn transcribes it on your own computer. Then you play the sound and put right what came out wrong.",
                       "Du har et langt opptak, og det som står på papiret, må stemme. Ravn transkriberer opptaket på din egen maskin. Så spiller du av lyden og retter det som ble feil.")}</p>
    <p class="get"><a class="button" href="{url(lang, 'download')}">{t("Download Ravn", "Last ned Ravn")}</a><a href="{url(lang, 'guide')}">{t("See how it works", "Se hvordan det virker")}</a></p>
    <p class="fine for">{t(*FOR)}</p>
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
  <h2>{t("What brings you here?", "Hva bringer deg hit?")}</h2>
  <div>{rows([
    (link(lang, "research", t("Interviews for research", "Intervjuer til forskning")), t("You have interviewed people for a thesis or a study and promised to look after what they said.", "Du har intervjuet folk til en oppgave eller en studie og lovet å passe på det de sa.")),
    (link(lang, "uni", t("At a university", "Ved et universitet")), t("The university has rules for recordings, and you wonder whether you may use Ravn.", "Universitetet har regler for opptak, og du lurer på om du får bruke Ravn.")),
    (link(lang, "fix", t("A transcript you already have", "En transkripsjon du har fra før")), t("Autotekst, Teams or Whisper has made one. It is not right yet.", "Autotekst, Teams eller Whisper har laget en, og den stemmer ikke helt.")),
    (link(lang, "subs", t("Subtitles for a film or a lecture", "Undertekster til film og forelesning")), t("The film is finished and must have subtitles before it goes out.", "Filmen er ferdig, og den må ha undertekster før den legges ut.")),
  ])}{more(lang, "uses", t("A quote for an article, oral history, a meeting of many hours", "Et sitat til en sak, muntlig historie, et møte på mange timer"))}</div>
</section>

<section class="split">
  <h2>{t("Your hands stay on the keyboard", "Hendene blir på tastaturet")}</h2>
  {facts([
    (t("You see where the sound is", "Du ser hvor lyden er"), t("The word being said is marked. <kbd>Ctrl</kbd>+<kbd>J</kbd> plays from the cursor, and a click on a sentence takes the recording there.", "Ordet som blir sagt, er markert. <kbd>Ctrl</kbd>+<kbd>J</kbd> spiller av fra markøren, og klikker du på en setning, spiller opptaket derfra.")),
    (t("Typing doesn't stop it", "Lyden går mens du skriver"), t("Correct a word and the sound carries on. The text does not scroll away from where you are typing.", "Rett et ord, og lyden fortsetter. Teksten blir stående der du skriver.")),
    (t("Tab stops the sound, and steps back", "Tab stopper lyden og går litt tilbake"), t("Press it again and you hear the last second and a half once more, so you pick up the thread at once.", "Trykk en gang til, så får du det siste halvannet sekundet om igjen og finner tråden med en gang.")),
    (t("Slower where it is hard", "Saktere der det er vanskelig"), t("<kbd>Alt</kbd>+<kbd>−</kbd> goes down to half speed, and the voices keep their pitch. Through the easy parts you can go up to double.", "<kbd>Alt</kbd>+<kbd>−</kbd> går ned til halv fart, og stemmene beholder tonehøyden. Der det går lett, kan du doble farten.")),
  ])}
</section>

<section class="entry">
  <div>
    <h2>{t("The same name is wrong all the way through.", "Det samme navnet er feil hele veien.")}</h2>
    <p>{t("Correct it everywhere at once, or look at each place first. Ravn also shows words spelled almost the same. One <kbd>Ctrl</kbd>+<kbd>Z</kbd> takes it all back.", "Rett det overalt på én gang, eller se på hvert sted først. Ravn viser også ord som er skrevet nesten likt. Ett trykk på <kbd>Ctrl</kbd>+<kbd>Z</kbd> angrer alt.")}</p>
    {more(lang, "guide", t("Names and speakers", "Navn og talere"), "#names")}
  </div>
  {shot(lang, "replace", alt["replace"])}
</section>

<section class="band lichen">
  <div class="inside entry flip">
    <div>
      <h2>{t("“I promised them it would stay with me.”", "«Jeg har lovet at det blir hos meg.»")}</h2>
      <p>{t("Nothing is uploaded, neither sound nor text. Ravn only goes online to download its speech models, and it asks you first.", "Ingenting lastes opp, verken lyd eller tekst. Ravn går bare på nett for å hente talemodellene, og spør deg først.")}</p>
      {more(lang, "private", t("What leaves the computer", "Hva som forlater maskinen"))}
      {more(lang, "uni", t("At a university: what to ask first", "Ved et universitet: hva du må spørre om først"))}
    </div>
    {locked(t)}
  </div>
</section>

<section class="split">
  <h2>{t("“I won't get through it today.”", "«Jeg rekker ikke alt i dag.»")}</h2>
  <div>{facts([
    (t("It saves by itself", "Den lagrer av seg selv"), t("The text is in a file of its own beside the recording, and Ravn tells you if it can't save.", "Teksten ligger i en egen fil ved siden av opptaket, og Ravn sier fra hvis den ikke får lagret.")),
    (t("It knows where you were", "Den vet hvor du var"), t("<kbd>Ctrl</kbd>+<kbd>Enter</kbd> marks how far you have checked. Next time, Ravn opens where you left off.", "<kbd>Ctrl</kbd>+<kbd>Enter</kbd> merker hvor langt du har rettet. Neste gang åpner Ravn der du slapp.")),
    (t("Yesterday's text is still there", "Gårsdagens tekst finnes fortsatt"), t("Ravn keeps one version for every hour you work, up to forty.", "Ravn tar vare på én versjon for hver time du arbeider, opptil førti.")),
    (t("You can stop while it is still writing", "Du kan stoppe mens den skriver"), t("Close the lid or the program before the draft is done, and Ravn goes on from where it was when you open the transcript again.", "Lukker du lokket eller programmet før utkastet er ferdig, fortsetter Ravn der den slapp når du åpner transkripsjonen igjen.")),
  ])}{more(lang, "guide", t("Stop, and carry on another day", "Stopp, og fortsett en annen dag"), "#later")}</div>
</section>

<section class="entry">
  <div>
    <h2>{t("Then the real work starts, in another program.", "Så begynner det egentlige arbeidet, i et annet program.")}</h2>
    <p>{t("Say where the text is going. Ravn puts names and times where that program's own instructions ask for them, and what you highlighted is highlighted in Word too.", "Si hvor teksten skal. Ravn setter navn og tider der programmets egen veiledning vil ha dem, og det du har merket med farge, har fargen i Word også.")}</p>
    {more(lang, "guide", t("Every export format", "Alle eksportformatene"), "#export")}
  </div>
  {shot(lang, "export", alt["export"])}
</section>

<section class="band night">
  <div class="inside entry">
    <div>
      <h2>{t("“I need to see the picture too.”", "«Jeg må se bildet også.»")}</h2>
      <p>{t("Click the sentence, and the video goes there. The subtitle is on the picture. Drag it where you want it.", "Klikk på setningen, så går videoen dit. Underteksten står på bildet. Dra den dit du vil ha den.")}</p>
      {more(lang, "subs", t("Subtitles for a film or a lecture", "Undertekster til film og forelesning"))}
    </div>
    {shot(lang, "film", alt["film"])}
  </div>
</section>

<section class="split">
  <h2>{t("“I already have a transcript.”", "«Jeg har en transkripsjon fra før.»")}</h2>
  <div class="prose">
    <p>{t("Word, plain text, Markdown, subtitles or Whisper's JSON: open it with its recording, and go on in Ravn.", "Word, ren tekst, Markdown, undertekster eller JSON fra Whisper: Åpne den sammen med opptaket, og fortsett i Ravn.")}</p>
    <p>{t("No times in it, or the wrong ones? Ravn listens and finds when each word is said, without changing a letter.", "Mangler den tider, eller er de feil? Ravn lytter og finner når hvert ord blir sagt, uten å endre en bokstav.")}</p>
    {more(lang, "fix", t("A transcript you already have", "En transkripsjon du har fra før"))}
  </div>
</section>

<section class="split">
  <h2>{t("Not sure how to go about it?", "Usikker på hvordan du går fram?")}</h2>
  <div>{rows([
    (link(lang, "time", t("How long does it take?", "Hvor lang tid tar det?")), t("One study found a little over two hours for each hour of interview. You can find your own number in half an hour.", "I én studie tok det litt over to timer for hver time intervju. Du finner ditt eget tall på en halvtime.")),
    (link(lang, "exact", t("How exact should it be?", "Hvor ordrett skal det være?")), t("Every sound, every word, or a text that reads well. Decide before the first interview.", "Hver lyd, hvert ord eller en tekst som er god å lese. Bestem deg før det første intervjuet.")),
    (link(lang, "errors", t("What the model gets wrong", "Feilene modellen gjør")), t("The mistakes you can see, and the ones you only hear.", "Feilene du kan se, og de du bare hører.")),
    (link(lang, "names", t("Taking the names out", "Å ta ut navnene")), t("Replacing a name takes a minute. Making sure that nobody is recognised takes longer.", "Å bytte ut et navn tar et minutt. Å sørge for at ingen blir kjent igjen, tar lengre tid.")),
  ])}{more(lang, "handbook", t("The handbook: ten chapters for any program", "Håndboka: ti kapitler for alle programmer"))}</div>
</section>

<section class="split">
  <h2>{t("Before you download", "Før du laster ned")}</h2>
  <div>{facts([
    (t("It runs on Linux", "Den går på Linux"), t(f"On a 64-bit PC, and it needs no graphics card. Versions for Mac and Windows are being made. {link(lang, 'others', 'What you can use meanwhile')}.", f"På en 64-bits PC, og den trenger ikke skjermkort. Versjoner for Mac og Windows er under arbeid. {link(lang, 'others', 'Hva du kan bruke i mellomtiden')}.")),
    (t("The draft has mistakes", "Utkastet har feil"), t(f"Mostly in names, and now and then there is a sentence nobody said. Count on listening to everything. {link(lang, 'errors', 'What to look for')}.", f"Først og fremst i navn, og av og til står det en setning ingen har sagt. Regn med å lytte til alt. {link(lang, 'errors', 'Hva du bør se etter')}.")),
    (t("Norwegian comes out in Bokmål", "Norsk kommer ut på bokmål"), t(f"Whatever the dialect. English and 24 other languages share a second model. {link(lang, 'languages', 'Languages')}.", f"Uansett dialekt. Engelsk og 24 andre språk deler én modell. {link(lang, 'languages', 'Språk')}.")),
    (t("It is new", "Den er ny"), t("The first version came out in December 2026, and few have used it. Your text is never locked in: export it to Word or plain text whenever you like.", "Den første versjonen kom i desember 2026, og få har brukt den. Teksten din er aldri låst inne: Eksporter den til Word eller ren tekst når du vil.")),
  ])}{more(lang, "limits", t("Everything Ravn can't do", "Alt Ravn ikke kan"))}</div>
</section>
"""
