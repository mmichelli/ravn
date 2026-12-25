"""The handbook: how to transcribe a recording, whichever program is used.  Each chapter ends with what Ravn does about it.

What others have found out has a link to where they say so (web/sources.py).  What has no link is our own advice."""
from parts import CHAPTERS, GITHUB, META, a, books, bullets, chapter, film, keys as k, link, locked, long, page_head, part, prose, table
from sources import *


def handbook(t, lang):
    about = {
        "record": t("Ten minutes of care that save hours.", "Ti minutters omtanke som sparer timer."),
        "exact": t("Every <i>um</i>, every word, or a text that reads well.", "Hvert <i>eh</i>, hvert ord, eller en tekst som er god å lese."),
        "time": t("What others have measured, and how to find your own number.", "Hva andre har målt, og hvordan du finner ditt eget tall."),
        "method": t("What to do first and last, from the first minute to the last check.", "Hva du gjør først og sist, fra det første minuttet til den siste kontrollen."),
        "errors": t("The mistakes that look like mistakes, and the ones that don't.", "Feilene som ser ut som feil, og de som ikke gjør det."),
        "unheard": t("Unclear words, pauses, laughter and two people at once.", "Utydelige ord, pauser, latter og to som snakker samtidig."),
        "consent": t("What to tell the person you record, and where recordings go astray.", "Hva du sier til den du skal ta opp, og hvor opptak kommer på avveie."),
        "names": t("All the places a name can hide.", "Alle stedene et navn kan gjemme seg."),
        "readable": t("Length, speed, and where to break a line.", "Lengde, fart og hvor linjen skal deles."),
        "analysis": t("What each program reads, and how to try it.", "Hva hvert program leser, og hvordan du prøver."),
    }
    items = "".join(f'<li><a href="{META[lang][c].url}"><h3>{META[lang][c].name}</h3><p>{about[c]}</p></a></li>' for c in CHAPTERS)
    return page_head(t("How to transcribe a recording", "Slik transkriberer du et opptak"), t("Ten short chapters, from before you press record to the file your analysis program reads. They apply whichever program you use.", "Ti korte kapitler, fra før du trykker på opptak til filen ligger i analyseprogrammet. De gjelder uansett hvilket program du bruker."), books(t)) + f"""
<section class="split"><h2>{t("The chapters", "Kapitlene")}</h2><ol class="contents">{items}</ol></section>""" + part(t("How it is made", "Slik er den laget"), prose(
        t("What others have found out has a link to where they say so. What has no link is our own advice, and you may know better. If something is wrong, " + a(GITHUB + "/issues", "tell us") + ".", "Det andre har funnet ut, har en lenke til der de sier det. Det som ikke har lenke, er våre egne råd, og du vet kanskje bedre. Er noe feil, så " + a(GITHUB + "/issues", "si fra") + "."),
        t(f"Each chapter ends with what Ravn does about it. {link(lang, 'uses', 'What brings you here?')} has a page for each kind of recording.", f"Hvert kapittel slutter med hva Ravn gjør med saken. Under {link(lang, 'uses', 'Hva bringer deg hit?')} finner du en side for hvert slags opptak.")))


def record(t, lang):
    return chapter(lang, "record", t("The best time to correct a transcript is before the recording is made. No model, and no patience, gets back a word that drowned in a coffee grinder.", "En transkripsjon rettes lettest før opptaket er gjort. Ingen modell, og ingen tålmodighet, får tilbake et ord som druknet i en kaffekvern."), f"""
<h2>{t("Put the microphone close", "Legg mikrofonen nær")}</h2>
<p>{t("The distance from mouth to microphone means more than what the microphone cost. A phone within arm's reach of both of you is better than a fine microphone at the end of the table. Put it on a folded cloth, so that it does not pick up every cup that is set down.", "Avstanden fra munn til mikrofon betyr mer enn hva mikrofonen kostet. En telefon en armlengde fra dere begge er bedre enn en fin mikrofon ytterst på bordet. Legg den på en brettet klut, så den ikke fanger opp hver kopp som settes ned.")}</p>
<h2>{t("Listen to the room", "Lytt til rommet")}</h2>
<p>{t("Be quiet for ten seconds before you start. You will hear the fridge, the fan and the road. A small room with curtains and a sofa is better than a large one with bare walls. A café is the worst of all.", "Vær stille i ti sekunder før dere begynner. Da hører du kjøleskapet, viften og veien. Et lite rom med gardiner og sofa er bedre enn et stort med nakne vegger. En kafé er verst av alt.")}</p>
<h2>{t("One at a time", "Én om gangen")}</h2>
<p>{t("When two people speak at once, both are hard to transcribe, and it is hard to say who said what. Nod instead of saying <i>mm</i>. Wait a second after an answer. That also happens to be when people say the most interesting things.", "Når to snakker samtidig, er begge vanskelige å transkribere, og det er vanskelig å si hvem som sa hva. Nikk i stedet for å si <i>mm</i>. Vent et sekund etter et svar. Det er gjerne da folk sier det mest interessante.")}</p>
<h2>{t("Say the names out loud", "Si navnene høyt")}</h2>
<p>{t("Begin with the date, the place and who is there, and let each of them say their own name. Then you know which voice is whose. When a name or a term comes up that you can't spell, ask while the recording is running.", "Begynn med dato, sted og hvem som er til stede, og la alle si sitt eget navn. Da vet du hvilken stemme som er hvem sin. Dukker det opp et navn eller et uttrykk du ikke kan stave, så spør mens opptaket går.")}</p>
<h2>{t("Before you trust it", "Før du stoler på det")}</h2>
""" + bullets([
        t("Record half a minute and listen to it with headphones.", "Ta opp et halvt minutt, og hør på det med hodetelefoner."),
        t("Look at the battery and at how much room is left.", "Se på batteriet og på hvor mye plass som er igjen."),
        t("Turn off notifications, and put the phone in flight mode.", "Slå av varsler, og sett telefonen i flymodus."),
        t("Use two devices if the interview can't be done again.", "Bruk to opptakere hvis det ikke kan gjøres om igjen."),
        t("Copy the original afterwards, and leave it as it is. Each time sound is saved again as MP3 it loses a little.", "Kopier originalen etterpå, og la den være som den er. Hver gang lyd lagres på nytt som MP3, mister den litt."),
    ]), [t("Ravn opens what a phone or a recorder makes: MP3, M4A, WAV, FLAC, OGG and more, and film as MP4, MOV or MKV.", "Ravn åpner det en telefon eller en opptaker lager: MP3, M4A, WAV, FLAC, OGG og flere, og film som MP4, MOV eller MKV."),
         t("If you say how many people are speaking, it never finds more voices than that.", "Sier du hvor mange som snakker, finner den aldri flere stemmer enn det.")])


def exact(t, lang):
    return chapter(lang, "exact", t("People don't speak in sentences. How much of that belongs on the page depends on what the text is for, and you have to decide before you start.", "Folk snakker ikke i setninger. Hvor mye som skal med på papiret, kommer an på hva teksten skal brukes til, og det må du bestemme før du begynner."), f"""
<h2>{t("The same words, three ways", "De samme ordene på tre måter")}</h2>
""" + table((t("How", "Hvordan"), t("What it looks like", "Slik ser det ut"), t("When", "Når")), [
        (t("Every sound", "Hver lyd"), t("“Yes, no, I mean, we were, um, we were only [pause] fourteen, you know.”", "«Ja, nei, altså, vi var, eh, vi var jo bare [pause] fjorten år, vet du.»"), t("When <i>how</i> it is said is what you study", "Når det er <i>måten</i> det blir sagt på, du studerer")),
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
<p>{t(f"It tidies up without being asked. The National Library of Norway says of its own model that it writes {a(NB_WHISPER, 'the way people write')}, which may differ from what was said. Hesitations are mostly left out. If you need every sound, you have to put the hesitations back in yourself, and you should ask yourself whether it would be quicker to transcribe the whole recording by hand.", f"Den rydder uten å bli bedt om det. Nasjonalbiblioteket sier om sin egen modell at den skriver {a(NB_WHISPER, 'skriftspråk')}, og at det kan avvike fra det som ble sagt. Nøling blir stort sett utelatt. Trenger du hver lyd, må du sette lydene inn selv, og da bør du spørre deg selv om det går fortere å transkribere hele opptaket for hånd.")}</p>
""", [t("Norwegian comes out in Bokmål, whatever the dialect.", "Norsk kommer ut på bokmål, uansett dialekt."),
      t("What you type stands. Ravn never tidies your words.", "Det du skriver, blir stående. Ravn rydder aldri i ordene dine.")])


def time(t, lang):
    return chapter(lang, "time", t("Longer than you think. But half an hour is enough to work out how long, and that beats finding out in the last week.", "Lengre enn du tror, men etter en halvtime kan du regne det ut, og det er bedre enn å oppdage det den siste uka."), f"""
<h2>{t("What others have measured", "Hva andre har målt")}</h2>
""" + table((t("For one hour of interview", "For én time intervju"), t("Working time", "Arbeidstid")), [
        (t("Typing it all from scratch", "Skrive alt fra bunnen av"), t("5 to 10 hours", "5 til 10 timer")),
        (t("Correcting an automatic draft", "Rette et utkast fra maskinen"), t("2 hours and 19 minutes", "2 timer og 19 minutter")),
    ]) + f"""
<p>{t(f"Both numbers are from {a(STUDY, 'a study of one doctoral student')} who corrected twelve interviews, nine hours and forty minutes of sound in all: 22 hours of work, spread over 19 sittings. In the drafts 17 of every 100 words were wrong. It is one person and one project, so read it as an example. At that pace, twelve interviews of an hour each take about 28 hours.", f"Begge tallene er fra {a(STUDY, 'en studie av én doktorgradsstudent')} som rettet tolv intervjuer, til sammen ni timer og førti minutter med lyd: 22 timers arbeid fordelt på 19 økter. I utkastene var 17 av 100 ord feil. Det er én person og ett prosjekt, så les det som et eksempel. I det tempoet tar tolv intervjuer på en time hver rundt 28 timer.")}</p>
<p>{t(f"It can also go the other way. OsloMet warns its staff that correcting {a(OSLOMET_STAFF, 'may take as long as typing it yourself')}.", f"Det kan også gå den andre veien. OsloMet advarer sine ansatte om at rettingen {a(OSLOMET_STAFF, 'kan ta like lang tid som å skrive det selv')}.")}</p>
<h2>{t("Find your own number", "Finn ditt eget tall")}</h2>
<p>{t("Take ten minutes from the middle of a typical recording, not from the start, where everybody is polite and speaks clearly. Correct them as carefully as you mean to do the rest, and time yourself. If it took 25 minutes, an hour takes two and a half.", "Ta ti minutter fra midten av et typisk opptak, ikke fra begynnelsen, der alle er høflige og snakker tydelig. Rett dem like nøye som du har tenkt å gjøre med resten, og ta tiden. Tok det 25 minutter, tar en time to og en halv.")}</p>
<h2>{t("When to start with a blank page", "Når du bør begynne med blanke ark")}</h2>
<p>{t(f"If you change every third word, the draft is in your way. The same goes if you need every sound, or if you want to know the material by heart. Some researchers transcribe by hand on purpose, {a(UIO_BLOG, 'because it brings them closer to the material')}.", f"Retter du hvert tredje ord, står utkastet i veien. Det samme gjelder hvis du trenger hver lyd, eller hvis poenget er å komme tett på materialet. Noen forskere transkriberer for hånd med vilje, {a(UIO_BLOG, 'fordi det bringer dem nærmere materialet')}.")}</p>
<h2>{t("Take breaks", "Ta pauser")}</h2>
<p>{t("Correcting looks easier than typing, but your eyes read what ought to be there. When you notice that you have read a whole turn without hearing it, mark the place and take a break.", "Å rette ser lettere ut enn å skrive, men øynene leser det som burde ha stått der. Når du merker at du har lest en hel replikk uten å høre den, så merk stedet og ta en pause.")}</p>
""", [t(f"{k('Ctrl', 'Enter')} marks how far you have checked, and {k('F7')} takes you back there.", f"{k('Ctrl', 'Enter')} merker hvor langt du har rettet, og med {k('F7')} kommer du tilbake dit."),
      t("We have not measured how much time Ravn saves, so we don't say.", "Vi har ikke målt hvor mye tid Ravn sparer, så det sier vi ikke noe om.")], long(t))


def method(t, lang):
    return chapter(lang, "method", t("There is one way to know that the text is right, and that is to hear every word of it. But the order you do things in decides whether you have to do it twice.", "Bare ved å høre hvert ord kan du vite at teksten er riktig. Men rekkefølgen avgjør om du må gjøre det to ganger."), f"""
<h2>{t("1. Get to know the voices", "1. Bli kjent med stemmene")}</h2>
<p>{t("Listen to the first five minutes without correcting anything. Find out who is who and give them names. Write a list of the names and terms that come up, and find out how they are spelled.", "Lytt til de første fem minuttene uten å rette noe. Finn ut hvem som er hvem, og gi dem navn. Skriv en liste over navn og uttrykk som går igjen, og finn ut hvordan de skrives.")}</p>
<h2>{t("2. Put the names right everywhere", "2. Rett navnene overalt")}</h2>
<p>{t("Do it now and not at the end. Then you don't have to stop at the same name forty times.", "Gjør det nå og ikke til slutt. Da slipper du å stoppe ved det samme navnet førti ganger.")}</p>
<h2>{t("3. Go through with the sound on", "3. Gå gjennom med lyden på")}</h2>
<p>{t("Let it play, and read along. Correct what is wrong, without stopping the sound if you can. At a hard place, go back once and then once more, slowly. If you still don't hear it, mark it and go on: three words must not cost you ten minutes.", "La lyden gå, og les med. Rett det som er feil, helst uten å stoppe lyden. På et vanskelig sted går du tilbake én gang, og én gang til, sakte. Hører du det fortsatt ikke, så merk det og gå videre: Tre ord må ikke koste deg ti minutter.")}</p>
<h2>{t("4. Go back to what you marked", "4. Gå tilbake til det du merket")}</h2>
<p>{t("Now you know the voice and what they were talking about. Half of the hard places are often easy the next day.", "Nå kjenner du stemmen og vet hva de snakket om. Halvparten av de vanskelige stedene er gjerne lette dagen etter.")}</p>
<h2>{t("5. Read it without the sound", "5. Les den uten lyden")}</h2>
<p>{t("Read as somebody who was not there. Where a sentence makes you stop, listen again. It may be what they said, or it may be a word you let through.", "Les som en som ikke var der. Der en setning får deg til å stoppe, lytter du igjen. Kanskje var det det de sa, og kanskje er det et ord du slapp gjennom.")}</p>
<h2>{t("6. Take three samples", "6. Ta tre stikkprøver")}</h2>
<p>{t("Pick three separate minutes at random and check them word by word. If you find more than a slip or two, the rest has more as well. Ask somebody else to do it if you can: you no longer hear your own mistakes.", "Velg tre tilfeldige minutter, og kontroller dem ord for ord. Finner du mer enn en glipp eller to, er det flere i resten også. Få en annen til å gjøre det hvis du kan: Dine egne feil hører du ikke lenger.")}</p>
""", [t(f"{k('Tab')} stops, and goes back a second and a half, so that you hear the word again.", f"{k('Tab')} stopper og går halvannet sekund tilbake, så du hører ordet om igjen."),
      t(f"{k('Alt', '−')} slows down and {k('Alt', '←')} goes back five seconds, and your hands stay on the keys.", f"{k('Alt', '−')} senker farten, og {k('Alt', '←')} går fem sekunder tilbake, uten at du slipper tastaturet."),
      t("Mark hard places in a colour, and take the colour away when they are solved.", "Marker vanskelige steder med en farge, og fjern fargen når de er løst.")])


def errors(t, lang):
    return chapter(lang, "errors", t("Some mistakes you see at once. The dangerous ones are correctly spelled and fit the sentence, but were never said.", "Noen feil ser du med en gang. De farlige er riktig stavet og passer i setningen, men ble aldri sagt."), f"""
<h2>{t("The ones you see", "De du ser")}</h2>
<p>{t("Names, terms, foreign words and words that sound alike. They look odd on paper, so you stop at them.", "Navn, faguttrykk, fremmedord og ord som høres like ut. De ser rare ut på papiret, så du stopper ved dem.")}</p>
<h2>{t("The ones that turn the meaning round", "De som snur meningen")}</h2>
<p>{t("Small words are said quickly: <i>not</i>, <i>can</i> and <i>can't</i>, <i>fifteen</i> and <i>fifty</i>. The sentence reads just as well without them, or with the wrong one. Listen especially closely to what is denied, and to every number and date.", "Små ord blir sagt fort: <i>ikke</i>, <i>noen</i> og <i>ingen</i>, <i>femten</i> og <i>femti</i>. Setningen er like god uten dem, eller med feil ord. Lytt ekstra nøye til det som blir benektet, og til hvert tall og hver dato.")}</p>
<h2>{t("The ones nobody said", "De ingen har sagt")}</h2>
<p>{t(f"A speech model can write whole sentences that were never spoken. Researchers who went through what a speech model wrote in 2023 found it in {a(WHISPER, 'about one sound clip in a hundred')}, and a good third of what was made up could do harm. Long pauses seemed to set it off. Many of those recorded had difficulty speaking, and the models have changed since, so the number does not carry over to your recordings as it stands. The risk is still there.", f"En talemodell kan skrive hele setninger som aldri ble sagt. Forskere som gikk gjennom det en talemodell skrev i 2023, fant det i {a(WHISPER, 'omtrent ett av hundre lydklipp')}, og godt over en tredel av det oppdiktede kunne gjøre skade. Lange pauser så ut til å utløse det. Mange av dem som var tatt opp, hadde vansker med å snakke, og modellene er endret siden, så tallet gjelder ikke uten videre for dine opptak. Faren er der likevel.")}</p>
<h2>{t("The ones that are missing", "De som mangler")}</h2>
<p>{t("A remark in the background, the end of a sentence, a short <i>yes</i>. What is not there you cannot see, so this is the best reason to listen to everything and not only to what looks wrong.", "En kommentar i bakgrunnen, slutten av en setning, et kort <i>ja</i>. Det som ikke står der, kan du ikke se, så dette er den beste grunnen til å lytte til alt og ikke bare til det som ser feil ut.")}</p>
<h2>{t("The ones with the wrong name on", "De som har fått feil navn")}</h2>
<p>{t("Most often just where one stops and the other starts: the first words of an answer end up with the person who asked. Short remarks in the middle of somebody else's story also go astray.", "Oftest akkurat der den ene slutter og den andre begynner: De første ordene i svaret havner hos den som spurte. Korte innspill midt i en annens fortelling havner også galt.")}</p>
""", [t(f"In every language but Norwegian, words the model was unsure of are underlined, and {k('F8')} goes to the next. In Norwegian nothing is marked, because the model doesn't say.", f"På alle språk unntatt norsk setter Ravn en strek under ord modellen var usikker på, og {k('F8')} går til det neste. På norsk er ingenting merket, for modellen sier ikke fra."),
      t("Where Ravn hears speech and gets no words out of it, it writes <code>[…]</code>. Search for it.", "Der Ravn hører tale, men ikke får ord ut av den, skriver den <code>[…]</code>. Søk etter det."),
      t("A word without a line can still be wrong.", "Et ord uten strek er ikke dermed riktig."),
      t("We have not counted how often the models in Ravn write something nobody said.", "Vi har ikke talt hvor ofte modellene i Ravn skriver noe ingen har sagt.")])


def unheard(t, lang):
    return chapter(lang, "unheard", t("Sooner or later you come to a word you can't make out. An honest gap is worth more than a good guess.", "Før eller siden kommer du til et ord du ikke får tak i. Et ærlig hull er mer verdt enn en god gjetning."), f"""
<h2>{t("Before you give up", "Før du gir opp")}</h2>
""" + bullets([
        t("Put on headphones. It is the simplest thing you can do, and helps the most.", "Ta på hodetelefoner. Det er det enkleste du kan gjøre, og det som hjelper mest."),
        t("Listen to the whole sentence, and not only the word. Then slowly, then at normal speed again.", "Lytt til hele setningen og ikke bare ordet. Så sakte, så i vanlig fart igjen."),
        t("Look at the picture, if there is one. Lips help.", "Se på bildet, hvis det finnes. Lepper hjelper."),
        t("Go on, and come back tomorrow.", "Gå videre, og kom tilbake i morgen."),
        t("Ask somebody who knows the dialect or the trade, or the person who said it, as long as they are allowed to hear it.", "Spør noen som kan dialekten eller faget, eller den som sa det, så lenge de har lov til å høre opptaket."),
    ]) + f"""
<h2>{t("A set of marks you can use", "Et sett tegn du kan bruke")}</h2>
<p>{t("There is no single standard. What matters is that you use the same marks all the way through, and explain them at the top of the text.", "Det finnes ingen felles standard. Det viktige er at du bruker de samme tegnene hele veien og forklarer dem øverst i teksten.")}</p>
""" + table((t("What you hear", "Det du hører"), t("Write", "Skriv")), [
        (t("Nothing you can make out", "Ingenting du får tak i"), t("<code>[inaudible 33:05]</code>", "<code>[uhørlig 33:05]</code>")),
        (t("Probably this word", "Sannsynligvis dette ordet"), t("<code>[harbour?]</code>", "<code>[havna?]</code>")),
        (t("A pause that means something", "En pause som betyr noe"), "<code>[pause]</code>"),
        (t("Laughter, crying, a door", "Latter, gråt, en dør"), t("<code>[laughs]</code>", "<code>[ler]</code>")),
        (t("Somebody is interrupted", "Noen blir avbrutt"), t("<code>But then we-</code>", "<code>Men så ble vi-</code>")),
        (t("Two at once", "To samtidig"), t("A turn for each, and <code>[at once]</code> before the second", "En replikk til hver, og <code>[samtidig]</code> foran den andre")),
        (t("Something you have left out", "Noe du har utelatt"), t("<code>[left out: name of the ward]</code>", "<code>[utelatt: navnet på avdelingen]</code>")),
    ]) + f"""
<p>{t("Square brackets say: this is from me, and not from the speaker. Give the time with what can't be heard, so that others can try too.", "Hakeparentes betyr: Dette er fra meg og ikke fra den som snakker. Skriv tidspunktet ved det som ikke kan høres, så andre også kan prøve.")}</p>
<h2>{t("Never fill the gap", "Fyll aldri hullet")}</h2>
<p>{t("You know what the sentence is about, so your head offers you a word that fits. Then the sentence is no longer theirs. The question mark is there so that you can write what you think without claiming to know.", "Du vet hva setningen handler om, så hodet ditt byr på et ord som passer. Da er det ikke lenger det de sa. Spørsmålstegnet er der for at du skal kunne skrive det du tror, uten å påstå at du vet det.")}</p>
""", [t(f"{k('Alt', '−')} goes down to half speed, and voices keep their pitch.", f"{k('Alt', '−')} går ned til halv fart, og stemmene beholder tonehøyden."),
      t(f"Search for <code>[</code> with {k('Ctrl', 'F')} to find all the places you left open.", f"Søk etter <code>[</code> med {k('Ctrl', 'F')} for å finne alle stedene du lot stå åpne.")])


def consent(t, lang):
    return chapter(lang, "consent", t("The person you record should know what becomes of their voice. It is easier to explain before than after.", "Den du tar opp, bør vite hva som skjer med stemmen. Det er lettere å forklare før enn etter."), f"""
<h2>{t("A voice is personal data", "En stemme er en personopplysning")}</h2>
<p>{t(f"A recording can identify somebody even if no name is said. OsloMet tells its students that {a(OSLOMET, 'a voice counts as personal data')}, and that the project must be reported to Sikt before they start. Other institutions have their own rules, and outside Norway you have to ask your own institution. {link(lang, 'uni', 'What four Norwegian universities say')}.", f"Et opptak kan identifisere noen selv om ingen navn blir nevnt. OsloMet sier til studentene at {a(OSLOMET, 'en stemme er en personopplysning')}, og at prosjektet må meldes til Sikt før de begynner. Andre institusjoner har egne regler, så spør der du hører til. {link(lang, 'uni', 'Hva fire norske universiteter sier')}.")}</p>
<h2>{t("What to tell them", "Hva du bør si")}</h2>
""" + bullets([
        t("Why you are recording, and what the text will be used for", "Hvorfor du tar opp, og hva teksten skal brukes til"),
        t("Who will hear the recording, and who will read the text", "Hvem som får høre opptaket, og hvem som får lese teksten"),
        t("That a computer program writes the first draft, and whether it is on your own computer or with a company", "At et dataprogram skriver det første utkastet, og om det skjer på din egen maskin eller hos et selskap"),
        t("Whether they will be named, and whether they may read it before others do", "Om de blir navngitt, og om de får lese det før andre"),
        t("When the recording will be deleted, and that they can change their mind", "Når opptaket blir slettet, og at de kan trekke samtykket"),
    ]) + f"""
<h2>{t("Keep the promise", "Hold løftet")}</h2>
<p>{t("When a recording goes astray, the cause is seldom the transcribing. It is usually where the file was kept. Look at these:", "Når et opptak kommer på avveie, er det sjelden transkriberingen som er årsaken. Som regel handler det om hvor filen lå. Se på dette:")}</p>
""" + bullets([
        t("The phone it was recorded on, which may copy everything to a cloud service", "Telefonen det ble tatt opp på, som kanskje kopierer alt til en skytjeneste"),
        t("A folder that is shared or synchronised with OneDrive, Dropbox or iCloud", "En mappe som er delt eller synkronisert med OneDrive, Dropbox eller iCloud"),
        t("A disk that is not encrypted, in a laptop that can be left on a train", "En disk som ikke er kryptert, i en bærbar maskin som kan bli glemt på toget"),
        t("Backups, which remember what you have deleted", "Sikkerhetskopier, som husker det du har slettet"),
        t("The file name: <code>interview-kari-nordmann.mp3</code>", "Filnavnet: <code>intervju-kari-nordmann.mp3</code>"),
    ]) + f"""
<p class="fine">{t("This is common sense and not legal advice.", "Dette er folkeskikk og ikke juridisk rådgivning.")}</p>
""", [t(f"Neither sound nor text is sent anywhere. {link(lang, 'private', 'What leaves the computer')}.", f"Verken lyd eller tekst sendes noe sted. {link(lang, 'private', 'Hva som forlater maskinen')}."),
      t(f"The text is saved beside the recording, so it is as safe as that folder. Earlier versions of it are {link(lang, 'private', 'among Ravn\'s own files')}, so look after that folder too.", f"Teksten lagres ved siden av opptaket, så den er like trygg som den mappen. Tidligere versjoner ligger {link(lang, 'private', 'blant Ravns egne filer')}, så pass på den mappen også."),
      t("Ravn remembers nobody's voice unless you turn it on for that person. Ask them about that separately.", "Ravn husker ingens stemme uten at du slår det på for den personen. Spør personen særskilt om det.")], locked(t))


def names(t, lang):
    return chapter(lang, "names", t("Replacing Kari with “Participant 3” takes a minute. Making sure that nobody recognises Kari takes longer.", "Å bytte ut Kari med «Deltaker 3» tar et minutt. Å sørge for at ingen kjenner igjen Kari, tar lengre tid."), f"""
<h2>{t("Pseudonymised or anonymous?", "Pseudonymisert eller anonym?")}</h2>
<p>{t("If there is a list somewhere that says who Participant 3 is, the text is <i>pseudonymised</i>, and in the eyes of the law it is still about a person. It is <i>anonymous</i> only when nobody can find their way back, you included. As long as you have the recording, that is not the case.", "Finnes det en liste et sted som sier hvem Deltaker 3 er, er teksten <i>pseudonymisert</i>, og i lovens øyne handler den fortsatt om en person. <i>Anonym</i> er den først når ingen kan finne veien tilbake, heller ikke du. Så lenge du har opptaket, er den ikke det.")}</p>
<h2>{t("What gives people away", "Det som røper folk")}</h2>
""" + bullets([
        t("Names of others: children, colleagues, the doctor", "Navn på andre: barn, kolleger, legen"),
        t("Places and workplaces, above all small ones", "Steder og arbeidsplasser, særlig små"),
        t("A title only one person has", "En tittel bare én person har"),
        t("Dates, illnesses, a story that was in the paper", "Datoer, sykdommer, en historie som sto i avisen"),
        t("The way they talk. A rare dialect word can be as good as a signature.", "Måten de snakker på. Et sjeldent dialektord kan være like godt som en underskrift."),
    ]) + f"""
<p>{t("Replace each of these with something that keeps the meaning: <i>[a town in the north]</i> says more than <i>[place]</i>, and no more than it should.", "Bytt det ut med noe som beholder meningen: <i>[en by i nord]</i> sier mer enn <i>[sted]</i>, og ikke mer enn det skal.")}</p>
<h2>{t("Do it in this order", "Gjør det i denne rekkefølgen")}</h2>
<ol class="steps">
<li>{t("Finish correcting first, with the real names, where the recording is allowed to be. It is hard to check a text against the sound when they say different things.", "Rett ferdig først, med de virkelige navnene, der opptaket får ligge. Det er vanskelig å kontrollere en tekst mot lyden når de sier ulike ting.")}</li>
<li>{t("Make the list of who is who, and keep it apart from the text.", "Lag listen over hvem som er hvem, og oppbevar den et annet sted enn teksten.")}</li>
<li>{t("Replace one name at a time. Remember forms such as <i>Kari's</i> and <i>Kåre and Kari</i>, and nicknames.", "Erstatt ett navn om gangen. Husk former som <i>Karis</i>, og kallenavn.")}</li>
<li>{t("Export the text to a new file, and read that file from beginning to end. Searching only finds what you thought of.", "Eksporter teksten til en ny fil, og les den fra begynnelse til slutt. Søk finner bare det du har tenkt på.")}</li>
<li>{t("Look at the name of the file as well.", "Se på navnet på filen også.")}</li>
</ol>
""", [t(f"{k('Ctrl', 'H')} replaces a name everywhere in the transcript that is open, and shows similar spellings. When you rename a speaker, the name changes on every turn of theirs, but not where others say it: search for it too.", f"{k('Ctrl', 'H')} erstatter et navn overalt i transkripsjonen som er åpen, og viser lignende skrivemåter. Gir du en taler nytt navn, endres det ved hver replikk, men ikke der andre sier det: Søk etter det også."),
      t("<b>Pass on the exported file</b> you have read through, and not the <code>.ravn</code> file you have worked in. That one names the recording, and is made to be opened together with it.", "<b>Gi fra deg den eksporterte filen</b> du har lest gjennom, og ikke <code>.ravn</code>-filen du har arbeidet i. Den har navnet på opptaket, og er laget for å åpnes sammen med det."),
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
<p>{t(f"These are habits of the trade, for English, and not law. The Norwegian rules ask for {a(CAPTIONS, 'what is said, who says it and the sounds that matter')}, and set no line length and no speed. If you make subtitles for somebody, ask for their own rules first.", f"Dette er fagets egne vaner, for engelsk, og ikke lov. De norske reglene krever {a(CAPTIONS, 'det som blir sagt, hvem som sier det, og lydene som betyr noe')}, og setter ingen linjelengde og ingen fart. Lager du undertekster for noen, så spør etter deres egne regler først.")}</p>
<h2>{t("Break where the thought breaks", "Del der tanken deler seg")}</h2>
<p>{t("The eye wants to finish a line with something whole.", "Øyet vil gjerne avslutte en linje med noe helt.")}</p>
""" + table((t("Hard to read", "Tung å lese"), t("Easier", "Lettere")), [
        (t("We went out to the<br>lighthouse in the morning.", "Vi dro ut til det gamle<br>fyret om morgenen."), t("We went out to the lighthouse<br>in the morning.", "Vi dro ut til det gamle fyret<br>om morgenen.")),
    ]) + f"""
<h2>{t("Cut words, not meaning", "Stryk ord, ikke mening")}</h2>
<p>{t("When somebody talks fast, something has to go. At 180 words a minute, a subtitle that is up for two seconds has room for six words. Begin with <i>you know</i>, <i>sort of</i> and what is said twice. Keep names, numbers, and the word that the next shot answers. Do it last, and in a copy, if the text will also be used as a transcript.", "Når noen snakker fort, må noe vekk. Med 180 ord i minuttet har en undertekst som står i to sekunder, plass til seks ord. Begynn med <i>liksom</i>, <i>på en måte</i> og det som blir sagt to ganger. Behold navn, tall og det ordet som neste klipp svarer på. Gjør det til slutt, og i en kopi, hvis teksten også skal brukes som transkripsjon.")}</p>
<h2>{t("For those who can't hear", "For dem som ikke hører")}</h2>
<p>{t(f"For them it is not enough to write what is said. Say who is speaking when it can't be seen, and write the sounds that matter: <code>[the ferry horn]</code>. A new speaker gets a new subtitle. In Norway this is also {a(CAPTIONS, 'what the rules ask for')}.", f"For dem er det ikke nok å skrive det som blir sagt. Si hvem som snakker når det ikke synes, og skriv lydene som betyr noe: <code>[fergen tuter]</code>. En ny taler får en ny undertekst. I Norge er dette også {a(CAPTIONS, 'det reglene krever')}.")}</p>
""", [t("Ravn cuts the text into subtitles of at most two lines of 42 characters, lasting from one to seven seconds, and shows them on the picture. A subtitle can be shorter when the next one is close behind.", "Ravn deler teksten i undertekster på høyst to linjer med 42 tegn, som står fra ett til sju sekunder, og viser dem på bildet. En undertekst kan bli kortere når den neste kommer tett på."),
      t("It does not check the speed, so look out for those who talk fast.", "Den kontrollerer ikke farten, så følg med på dem som snakker fort.")], film(t))


def analysis(t, lang):
    return chapter(lang, "analysis", t("All three can play the sound from the text, if the times are where they expect them. They don't expect them in the same place.", "Alle tre kan spille av lyden fra teksten, hvis tidene står der programmet vil ha dem. De vil ikke ha dem på samme sted."), f"""
<h2>{t("What each of them reads", "Hva hvert av dem leser")}</h2>
""" + table((t("Program", "Program"), t("What its own help says", "Hva programmets egen hjelp sier"), t("Choose in Ravn", "Velg i Ravn")), [
        (a(NVIVO_WIN, t("NVivo on Windows", "NVivo på Windows")), t("A Word or text file with the time first in each paragraph, or a table with time, speaker and text", "En Word- eller tekstfil med tiden først i hvert avsnitt, eller en tabell med tid, taler og tekst"), t("NVivo on Windows: a table in a .docx", "NVivo på Windows: en tabell i en .docx")),
        (a(NVIVO_MAC, t("NVivo on Mac", "NVivo på Mac")), t("Plain text, with the name, a colon and a space before what is said", "Ren tekst, med navnet, kolon og mellomrom foran det som blir sagt"), t("NVivo on Mac: a .txt without times", "NVivo på Mac: en .txt uten tider")),
        (a(MAXQDA, "MAXQDA"), t("Preferably Word, with the time at the end of each paragraph", "Helst Word, med tiden på slutten av hvert avsnitt"), t("MAXQDA: a .docx with the time last", "MAXQDA: en .docx med tiden sist")),
        (a(ATLAS, "ATLAS.ti"), t("VTT among other formats, where it finds the speakers too", "Blant annet VTT, der den også finner talerne"), t("ATLAS.ti: a .vtt with whole turns", "ATLAS.ti: en .vtt med hele replikker")),
    ]) + f"""
<h2>{t("Try one minute first", "Prøv med ett minutt først")}</h2>
<p>{t("Ravn's files follow these instructions, but we have not had the programs to try them in. So don't export twelve interviews on the last day. Do this once, early on:", "Filene fra Ravn følger disse veiledningene, men vi har ikke programmene og har ikke fått prøvd filene i dem. Så ikke eksporter tolv intervjuer den siste dagen. Gjør dette én gang, tidlig:")}</p>
<ol class="steps">
<li>{t("Take a short recording with two people, and export it.", "Ta et kort opptak med to personer, og eksporter det.")}</li>
<li>{t("Import the text. The recording goes along only if it may be on the computer the analysis program is on: every name and the voice are still in it. Without it, skip the next step.", "Importer teksten. Opptaket blir bare med hvis det får ligge på maskinen analyseprogrammet står på: Alle navnene og stemmen er fortsatt i det. Uten opptaket hopper du over neste steg.")}</li>
<li>{t("Click a time near the end. Does the right place play?", "Klikk på en tid mot slutten. Spilles riktig sted av?")}</li>
<li>{t("Are the speakers there, with their names?", "Er talerne der, med navn?")}</li>
<li>{t("Look for <i>æ</i>, <i>ø</i>, <i>å</i> and quotation marks.", "Se etter <i>æ</i>, <i>ø</i>, <i>å</i> og anførselstegn.")}</li>
</ol>
<p>{t(f"Is something not working? {a(GITHUB + '/issues', 'Tell us')} which version you have and what happened, but never send us the interview.", f"Er det noe som ikke virker? {a(GITHUB + '/issues', 'Si fra')}, og skriv hvilken versjon du har, og hva som skjedde, men send oss aldri intervjuet.")}</p>
<h2>{t("Finish the text before you code it", "Gjør teksten ferdig før du koder")}</h2>
<p>{t("Once you have begun to code, the text has a life of its own in the analysis program. A correction in the transcript does not carry over, and importing again can cost you the codes. So correct first, take the names out next, and import last.", "Når du har begynt å kode, lever teksten sitt eget liv i analyseprogrammet. En rettelse i transkripsjonen blir ikke med dit, og importerer du på nytt, kan du miste kodene. Så rett først, ta deretter ut navnene, og importer til slutt.")}</p>
""", [t(f"{k('Ctrl', 'E')}, and choose the program the text is going to.", f"{k('Ctrl', 'E')}, og velg programmet teksten skal til."),
      t("The Word files for NVivo on Windows and for MAXQDA have the colours, bold and italics in them. We have not seen them in the programs.", "Word-filene for NVivo på Windows og for MAXQDA har fargene, fet og kursiv med. Vi har ikke sett dem i programmene.")])


PAGES = {
    "handbook": ("handbook/", "no/handbok/", "Handbook", "Håndbok", "How to transcribe an interview: a handbook in ten chapters", "From the recording to a text you can trust: how exact, how long it takes, how to listen through, what a speech model gets wrong, consent and names.", "Slik transkriberer du et intervju: en håndbok i ti kapitler", "Fra opptaket til en tekst du kan stole på: hvor ordrett, hvor lang tid, gjennomlyttingen, feilene en talemodell gjør, samtykke og navn.", handbook),
    "record": ("handbook/recording/", "no/handbok/opptaket/", "Record so that it can be transcribed", "Ta opp så det kan transkriberes", "How to record an interview that is easy to transcribe", "Where to put the microphone, which room to choose, and what to say first. Ten minutes of care that save hours of correcting.", "Slik tar du opp et intervju som er lett å transkribere", "Hvor mikrofonen skal stå, hvilket rom du velger, og hva du sier først. Ti minutters omtanke som sparer timer med retting.", record),
    "exact": ("handbook/how-exact/", "no/handbok/hvor-ordrett/", "How exact should it be?", "Hvor ordrett skal det være?", "Verbatim or easy to read? How exact a transcript should be", "Every sound, every word, or a text that reads well: the same sentence in three ways, and how to choose before you start.", "Ordrett eller lett å lese? Hvor nøyaktig en transkripsjon skal være", "Hver lyd, hvert ord eller en tekst som er god å lese: den samme setningen på tre måter, og hvordan du velger før du begynner.", exact),
    "time": ("handbook/how-long/", "no/handbok/hvor-lang-tid/", "How long does it take?", "Hvor lang tid tar det?", "How long does it take to transcribe an hour of interview?", "Five to ten hours from scratch, a little over two from a machine's draft, in one study. How to find your own number in half an hour.", "Hvor lang tid tar det å transkribere en time intervju?", "Fem til ti timer fra bunnen av, litt over to fra et maskinutkast, i én studie. Slik finner du ditt eget tall på en halvtime.", time),
    "method": ("handbook/listening-through/", "no/handbok/gjennomlyttingen/", "Listening through", "Gjennomlyttingen", "How to check a transcript against the recording", "Six steps from the first five minutes to the last sample, in an order that saves you from doing it twice.", "Slik kontrollerer du en transkripsjon mot opptaket", "Seks steg fra de første fem minuttene til den siste stikkprøven, i en rekkefølge som sparer deg for å gjøre det to ganger.", method),
    "errors": ("handbook/what-the-model-gets-wrong/", "no/handbok/feilene-modellen-gjor/", "What the model gets wrong", "Feilene modellen gjør", "Mistakes speech recognition makes, and how to find them", "Names, a lost “not”, missing words, the wrong speaker, and sentences nobody said. Which mistakes you see, and which you have to hear.", "Feilene talegjenkjenning gjør, og hvordan du finner dem", "Navn, et «ikke» som er borte, ord som mangler, feil taler og setninger ingen har sagt. Hvilke feil du ser, og hvilke du må høre.", errors),
    "unheard": ("handbook/what-cannot-be-heard/", "no/handbok/det-som-ikke-kan-hores/", "What can't be heard", "Det som ikke kan høres", "Inaudible words, pauses and laughter in a transcript", "What to try before you give up, and a set of marks for unclear words, pauses, laughter and two people speaking at once.", "Uhørlige ord, pauser og latter i en transkripsjon", "Hva du kan prøve før du gir opp, og et sett tegn for utydelige ord, pauser, latter og to som snakker samtidig.", unheard),
    "consent": ("handbook/consent/", "no/handbok/samtykke/", "Before you press record", "Før du trykker på opptak", "Consent and confidentiality when you record an interview", "What to tell the person you record, and where recordings go astray: phones, shared folders, backups and file names.", "Samtykke og fortrolighet når du tar opp et intervju", "Hva du bør si til den du tar opp, og hvor opptak kommer på avveie: telefoner, delte mapper, sikkerhetskopier og filnavn.", consent),
    "names": ("handbook/taking-names-out/", "no/handbok/ta-ut-navnene/", "Taking the names out", "Å ta ut navnene", "How to anonymise a transcript", "Pseudonymised is not anonymous. What gives people away, which order to work in, and the places where the names are still left.", "Slik anonymiserer du en transkripsjon", "Pseudonymisert er ikke anonymt. Hva som røper folk, hvilken rekkefølge du bør arbeide i, og stedene der navnene fortsatt står.", names),
    "readable": ("handbook/readable-subtitles/", "no/handbok/undertekster-som-kan-leses/", "Subtitles people have time to read", "Undertekster folk rekker å lese", "Subtitle length, speed and line breaks", "Two lines, 42 characters, at most seven seconds: the usual limits and where they are from, where to break a line, and what to cut.", "Lengde, fart og linjedeling i undertekster", "To linjer, 42 tegn, høyst sju sekunder: de vanlige grensene og hvor de kommer fra, hvor linjen skal deles, og hva du kan stryke.", readable),
    "analysis": ("handbook/nvivo-maxqda-atlas-ti/", "no/handbok/nvivo-maxqda-atlas-ti/", "On to NVivo, MAXQDA or ATLAS.ti", "Videre til NVivo, MAXQDA eller ATLAS.ti", "Import a transcript into NVivo, MAXQDA or ATLAS.ti", "Where each program wants names and times, how to try it with one minute first, and why the text must be finished before you code.", "Importer en transkripsjon i NVivo, MAXQDA eller ATLAS.ti", "Hvor hvert program vil ha navn og tider, hvordan du prøver med ett minutt først, og hvorfor teksten må være ferdig før du koder.", analysis),
}
