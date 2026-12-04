#!/usr/bin/env python3
"""Wave-6 re-measure: all 204 shared units (+ trees_fix) against the fresh
assembled 1.21.8 tree. Adapted from remeasure5.py (roll-up rule reproduced
from wave 5's counts: no hunks -> no-signal; all already-fixed ->
already-fixed; all applies -> applies; any differs -> differs; mix of
applies + already-fixed -> partial; else -> uncertain).
Usage: remeasure6.py [unit ...] (default: all).
Prints per-unit hunk statuses and writes remeasure6-1.21.8.json in COORD."""
import json, subprocess, sys, re, os
from collections import Counter

COORD = "/home/hatch/workspace/mcir-work/fix-e6-rebase-propagation"
TRIAGE = COORD + "/docs/e6-rebase-triage.json"
BASE = "/home/hatch/workspace/mcir-work/assembled-1.21.8-fresh"

def git(*args):
    return subprocess.run(["git","-C",COORD,*args],capture_output=True,text=True,check=True).stdout

def parse_hunks(diff_text):
    hunks=[]; cur_file=None; old=[]; new=[]; in_hunk=False; hdr=None; hfile=None
    for line in diff_text.splitlines():
        if line.startswith("+++ b/"):
            cur_file=line[6:]; in_hunk=False
        elif line.startswith("@@"):
            if hfile and (old or new): hunks.append((hfile,old,new,hdr))
            old=[]; new=[]; in_hunk=True; hdr=line; hfile=cur_file
        elif in_hunk:
            if line.startswith("-") and not line.startswith("---"): old.append(line[1:])
            elif line.startswith("+") and not line.startswith("+++"): new.append(line[1:])
    if hfile and (old or new): hunks.append((hfile,old,new,hdr))
    return hunks

def norm(lines):
    return [re.sub(r"\s+"," ",l).strip() for l in lines if l.strip()]

def lines_present(needles, haystack_text):
    needles=[n for n in norm(needles) if len(n)>12]
    if not needles: return None
    hay=norm(haystack_text.splitlines())
    idx=0
    for n in needles:
        found=False
        while idx<len(hay):
            if hay[idx]==n: found=True; idx+=1; break
            idx+=1
        if not found: return False
    return True

def classify(statuses):
    if not statuses: return "no-signal"
    s = set(statuses)
    if s == {"already-fixed"}: return "already-fixed"
    if s == {"applies"}: return "applies"
    if "differs" in s: return "differs"
    if "applies" in s and "already-fixed" in s: return "partial"
    return "uncertain"

triage=json.load(open(TRIAGE))
byid={}
for sec in ["shared","specific","uncertain"]:
    for r in triage[sec]:
        if isinstance(r,dict): byid[r["unit_id"]]=r
for r in triage.get("trees_fix",[]):
    if isinstance(r,dict): byid[r["unit_id"]]=r

ALL = [u["unit_id"] for u in triage["shared"]] + ["trees-56e86819"]
want=sys.argv[1:] or ALL
out={}
for uid in want:
    row=byid[uid]; sha=row["sha"]; files=row["files"]
    diff=git("show","--format=","--no-ext-diff",sha,"--",*files)
    hunks=parse_hunks(diff)
    hunks=[h for h in hunks if h[0] in files or ("versions/1.21.11/"+h[0]) in files or ("versions/1.21.7/"+h[0]) in files]
    sts=[]
    for f,old,new,hdr in hunks:
        if f.startswith("versions/1.21.11/"):
            rel=f[len("versions/1.21.11/"):]
        elif f.startswith("versions/1.21.7/"):
            rel=f[len("versions/1.21.7/"):]
        else:
            rel=f
        tp=os.path.join(BASE, rel)
        if not os.path.exists(tp): sts.append("file-absent"); continue
        text=open(tp,errors="replace").read()
        o=lines_present(old,text); n=lines_present(new,text)
        if n is True: sts.append("already-fixed")
        elif o is True: sts.append("applies")
        elif o is False and n is False: sts.append("differs")
        else: sts.append("no-signal")
    out[uid]={"item":row.get("item"),"hunks_total":len(hunks),"statuses":sts,
              "verdict":classify(sts),
              "hunks":[{"file":f,"hdr":h,"old":o,"new":n} for f,o,n,h in hunks]}
    print(uid, "item", row.get("item"), "hunks", len(hunks), classify(sts), dict(Counter(sts)))

with open(COORD+"/remeasure6-1.21.8.json","w") as f:
    json.dump(out,f,indent=1)
print("wrote remeasure6-1.21.8.json:", len(out), "units")
print("verdicts:", dict(Counter(r["verdict"] for r in out.values())))
