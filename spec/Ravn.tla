-------------------------------- MODULE Ravn --------------------------------
(***************************************************************************)
(* One recording and its transcript: the engine adds what it hears while   *)
(* the user corrects, the text is saved in the background, and anything    *)
(* may go wrong in between: the app or the engine dies, the disk stops     *)
(* taking writes, another program changes the file.                        *)
(*                                                                         *)
(* WHAT THE APP PROMISES                                                   *)
(*  1. YOURS STAYS YOURS - the engine never changes what the user has.     *)
(*  2. NO GAP, NO ECHO - every piece of the recording is transcribed once, *)
(*     in order, however often it is interrupted.                          *)
(*  3. NEVER BACKWARDS - what we write is never older than what we wrote.  *)
(*  4. A FAILED SAVE LOSES NOTHING - the file is as it was, and the user   *)
(*     is told as long as something is not saved for that reason.          *)
(*  5. THEIRS STAYS THEIRS - a file changed by another program is not      *)
(*     written over: ours is saved beside it.                              *)
(*  6. SAVED IN THE END - when the disk takes writes and the app runs on,  *)
(*     everything typed is on disk.  Closing the window waits for it.      *)
(***************************************************************************)
EXTENDS Naturals

CONSTANTS
    Pieces,    \* how many pieces the recording has      (model checking only)
    MaxEdits,  \* bound on corrections                   (model checking only)
    MaxBad     \* bound on things going wrong            (model checking only)

\* A transcript: how far the recording is heard, and which correction each piece
\* carries: 0 is as heard, n is the user's n-th.  `ver` counts every change to it.
Empty == [heard |-> 0, text |-> [i \in 1..Pieces |-> 0], ver |-> 0]
None  == [heard |-> 0, text |-> [i \in 1..Pieces |-> 0], ver |-> 999]

VARIABLES
    up,       \* whether the app is running
    doc,      \* the transcript in memory
    engine,   \* "off", or "on"
    pos,      \* the piece the engine is to hear next, counted from 0
    saving,   \* the version on its way to disk, or None
    told,     \* whether the user sees that saving fails
    closing,  \* the user has closed the window
    file,     \* our file on disk
    theirs,   \* another program changed the file since we last read or wrote it
    beside,   \* we have moved on to a file of our own beside theirs
    diskOk,   \* whether the disk takes writes
    edits, bad

vars == <<up, doc, engine, pos, saving, told, closing, file, theirs, beside, diskOk, edits, bad>>

Docs == [heard : 0..Pieces, text : [1..Pieces -> 0..MaxEdits], ver : 0..(Pieces + MaxEdits)]

TypeOK ==
    /\ up \in BOOLEAN /\ doc \in Docs /\ engine \in {"off", "on"} /\ pos \in 0..Pieces
    /\ saving \in Docs \cup {None} /\ told \in BOOLEAN /\ closing \in BOOLEAN
    /\ file \in Docs /\ theirs \in BOOLEAN /\ beside \in BOOLEAN
    /\ diskOk \in BOOLEAN /\ edits \in 0..MaxEdits /\ bad \in 0..MaxBad

Init ==
    /\ up = TRUE /\ doc = Empty /\ engine = "off" /\ pos = 0 /\ saving = None /\ told = FALSE
    /\ closing = FALSE /\ file = Empty /\ beside = FALSE
    \* Another window may have made a transcript of the same recording while this one asked for the language.
    /\ theirs \in BOOLEAN
    /\ diskOk = TRUE /\ edits = 0 /\ bad = 0

(***************************************************************************)
(* Transcribing and correcting, at the same time.                          *)
(***************************************************************************)

EngineStarts ==
    /\ up /\ ~closing /\ engine = "off" /\ doc.heard < Pieces
    /\ engine' = "on" /\ pos' = doc.heard
    /\ UNCHANGED <<up, doc, saving, told, closing, file, theirs, beside, diskOk, edits, bad>>

Hear ==
    /\ up /\ engine = "on" /\ pos < Pieces
    /\ doc' = [doc EXCEPT !.heard = pos + 1, !.ver = @ + 1]
    /\ pos' = pos + 1
    /\ engine' = IF pos + 1 = Pieces THEN "off" ELSE "on"
    /\ UNCHANGED <<up, saving, told, closing, file, theirs, beside, diskOk, edits, bad>>

EngineDies ==
    /\ engine = "on" /\ bad < MaxBad
    /\ engine' = "off" /\ bad' = bad + 1
    /\ UNCHANGED <<up, doc, pos, saving, told, closing, file, theirs, beside, diskOk, edits>>

Correct ==
    /\ up /\ ~closing /\ edits < MaxEdits
    /\ \E i \in 1..doc.heard : doc' = [doc EXCEPT !.text[i] = edits + 1, !.ver = @ + 1]
    /\ edits' = edits + 1
    /\ UNCHANGED <<up, engine, pos, saving, told, closing, file, theirs, beside, diskOk, bad>>

(***************************************************************************)
(* Saving: a copy is taken, and written while the user goes on.            *)
(***************************************************************************)

Unsaved == doc # file

SaveBegins ==
    /\ up /\ saving = None /\ Unsaved
    /\ saving' = doc
    /\ UNCHANGED <<up, doc, engine, pos, told, closing, file, theirs, beside, diskOk, edits, bad>>

SaveEnds ==
    /\ up /\ saving # None /\ diskOk
    /\ file' = saving /\ saving' = None /\ told' = FALSE
    \* Whoever changed the file keeps it: ours is a new file beside it.
    /\ beside' = (beside \/ theirs) /\ theirs' = FALSE
    /\ UNCHANGED <<up, doc, engine, pos, closing, diskOk, edits, bad>>

SaveFails ==
    /\ up /\ saving # None /\ ~diskOk
    /\ saving' = None /\ told' = TRUE
    /\ UNCHANGED <<up, doc, engine, pos, closing, file, theirs, beside, diskOk, edits, bad>>

(***************************************************************************)
(* The window is closed, the app dies, and it is opened again.             *)
(***************************************************************************)

Close == /\ up /\ ~closing /\ closing' = TRUE /\ engine' = "off"
         /\ UNCHANGED <<up, doc, pos, saving, told, file, theirs, beside, diskOk, edits, bad>>

Closed == /\ up /\ closing /\ ~Unsaved /\ saving = None
          /\ up' = FALSE /\ closing' = FALSE
          /\ UNCHANGED <<doc, engine, pos, saving, told, file, theirs, beside, diskOk, edits, bad>>

\* Killed in the middle of a write, the file is the old one or the new one, never half of each.
Crash ==
    /\ up /\ bad < MaxBad
    /\ up' = FALSE /\ closing' = FALSE /\ engine' = "off" /\ saving' = None /\ told' = FALSE /\ bad' = bad + 1
    /\ file' \in IF saving # None /\ diskOk /\ ~theirs THEN {file, saving} ELSE {file}
    /\ UNCHANGED <<doc, pos, theirs, beside, diskOk, edits>>

Open ==
    /\ ~up
    /\ up' = TRUE /\ doc' = file /\ pos' = file.heard /\ theirs' = FALSE
    /\ UNCHANGED <<engine, saving, told, closing, file, beside, diskOk, edits, bad>>

(***************************************************************************)
(* The rest of the computer.                                               *)
(***************************************************************************)

DiskStops  == /\ diskOk /\ bad < MaxBad /\ diskOk' = FALSE /\ bad' = bad + 1
              /\ UNCHANGED <<up, doc, engine, pos, saving, told, closing, file, theirs, beside, edits>>
DiskAgain  == /\ ~diskOk /\ diskOk' = TRUE
              /\ UNCHANGED <<up, doc, engine, pos, saving, told, closing, file, theirs, beside, edits, bad>>
OthersWrite == /\ up /\ ~theirs /\ bad < MaxBad /\ theirs' = TRUE /\ bad' = bad + 1
               /\ UNCHANGED <<up, doc, engine, pos, saving, told, closing, file, beside, diskOk, edits>>

Next == \/ EngineStarts \/ Hear \/ EngineDies \/ Correct \/ SaveBegins \/ SaveEnds \/ SaveFails
        \/ Close \/ Closed \/ Crash \/ Open \/ DiskStops \/ DiskAgain \/ OthersWrite

Fairness == /\ WF_vars(SaveBegins) /\ WF_vars(SaveEnds) /\ WF_vars(SaveFails)
            /\ WF_vars(DiskAgain) /\ WF_vars(Closed)

Spec == Init /\ [][Next]_vars /\ Fairness

(***************************************************************************)
(* The promises.                                                           *)
(***************************************************************************)

\* 1.  While the app runs, only the user changes a piece that is there.
YoursStaysYours == [][ (up /\ up' /\ edits' = edits) => doc'.text = doc.text ]_vars

\* 2.  What is heard grows by one piece at a time, and it is the next one.
NoGapNoEcho == [][ (up /\ up' /\ doc'.heard # doc.heard) => doc'.heard = doc.heard + 1 ]_vars
EngineIsWhereTheTextIs == (up /\ engine = "on") => pos = doc.heard

\* 3.
NeverBackwards == [][ file'.ver >= file.ver ]_vars

\* 4.
FailedSaveLosesNothing == [][ SaveFails => (file' = file /\ doc' = doc /\ told') ]_vars

\* 5.
TheirsStaysTheirs == [][ (theirs /\ file' # file) => beside' ]_vars

\* 6.
SavedInTheEnd == (up /\ Unsaved) ~> (~Unsaved \/ ~up)
ClosedHoldsEverything == [][ (Closed) => file = doc ]_vars
=============================================================================
