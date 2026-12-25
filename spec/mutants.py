#!/usr/bin/env python3
"""Break Ravn.tla in one deliberate way at a time, and see that TLC notices.

A promise is only worth trusting when breaking it is caught.

Usage: ./mutants.py /path/to/tla2tools.jar ["part of a name" ...]
"""
import os, re, shutil, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))

# (what is broken, text to find, replacement, promises of which one must catch it)
MUTANTS = [
 ("the engine writes over a correction", "/\\ doc' = [doc EXCEPT !.heard = pos + 1, !.ver = @ + 1]",
  "/\\ doc' = [doc EXCEPT !.heard = pos + 1, !.ver = @ + 1, !.text[1] = 0]", {"YoursStaysYours"}),
 ("the engine starts from the beginning again", "/\\ engine' = \"on\" /\\ pos' = doc.heard", "/\\ engine' = \"on\" /\\ pos' = 0",
  {"EngineIsWhereTheTextIs", "NoGapNoEcho"}),
 ("the engine skips a piece", "/\\ engine' = \"on\" /\\ pos' = doc.heard", "/\\ engine' = \"on\" /\\ pos' = IF doc.heard + 1 < Pieces THEN doc.heard + 1 ELSE doc.heard",
  {"EngineIsWhereTheTextIs", "NoGapNoEcho"}),
 ("a save is taken for done when it failed", "/\\ saving' = None /\\ told' = TRUE", "/\\ saving' = None /\\ told' = FALSE", {"FailedSaveLosesNothing"}),
 ("a failed save empties the file", "/\\ saving' = None /\\ told' = TRUE\n    /\\ UNCHANGED <<up, doc, engine, pos, closing, file, theirs,",
  "/\\ saving' = None /\\ told' = TRUE /\\ file' = Empty\n    /\\ UNCHANGED <<up, doc, engine, pos, closing, theirs,", {"FailedSaveLosesNothing", "NeverBackwards"}),
 ("another program's change is written over", "/\\ beside' = (beside \\/ theirs) /\\ theirs' = FALSE", "/\\ beside' = beside /\\ theirs' = FALSE", {"TheirsStaysTheirs"}),
 ("a new recording takes the place of a transcript there is", "/\\ beside' = (beside \\/ theirs)", "/\\ beside' = (beside \\/ (theirs /\\ file # Empty))", {"TheirsStaysTheirs"}),
 ("the window closes before the text is saved", "Closed == /\\ up /\\ closing /\\ ~Unsaved /\\ saving = None", "Closed == /\\ up /\\ closing /\\ saving = None", {"ClosedHoldsEverything"}),
 ("a failed save is not tried again", "/\\ up /\\ saving = None /\\ Unsaved\n", "/\\ up /\\ saving = None /\\ Unsaved /\\ ~told\n", {"SavedInTheEnd"}),
 ("a crash leaves half a file", "THEN {file, saving} ELSE {file}", "THEN {file, saving, Empty} ELSE {file}", {"NeverBackwards"}),
]

def run(jar, d):
    out = subprocess.run(["java", "-XX:+UseParallelGC", "-Djava.io.tmpdir=" + d, "-cp", jar, "tlc2.TLC", "-workers", "2",
                          "-metadir", os.path.join(d, "states"), "-config", "Ravn.cfg", "Ravn"], cwd=d, capture_output=True, text=True).stdout
    hit = set(re.findall(r"(?:Invariant|Action property|Temporal property) (\w+) (?:is|was) violated", out))
    # Older versions do not say which: only this one is about what happens in the end.
    if "Temporal properties were violated" in out: hit.add("SavedInTheEnd")
    if not hit and "No error has been found" not in out:
        hit.add("TLC-ERROR: " + " | ".join(l for l in out.splitlines() if "rror" in l or "violated" in l)[:300])
    return hit

def main():
    jar, only, survived = os.path.abspath(sys.argv[1]), sys.argv[2:], 0
    spec = open(os.path.join(HERE, "Ravn.tla")).read()
    for what, old, new, expect in MUTANTS:
        if only and not any(o in what for o in only): continue
        if spec.count(old) != 1:
            print(f"BROKEN   {what}: its text is there {spec.count(old)} times"); survived += 1; continue
        with tempfile.TemporaryDirectory() as d:
            open(os.path.join(d, "Ravn.tla"), "w").write(spec.replace(old, new))
            shutil.copy(os.path.join(HERE, "Ravn.cfg"), d)
            hit = run(jar, d)
        ok = bool(hit & expect)
        survived += not ok
        print(f"{'caught  ' if ok else 'SURVIVED'} {what} -> {', '.join(sorted(hit)) or 'nothing'}", flush=True)
    print(f"\n{survived} not caught as expected" if survived else "\nall mutants caught")
    sys.exit(1 if survived else 0)

main()
