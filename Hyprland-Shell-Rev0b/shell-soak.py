#!/usr/bin/env python3
"""Linux shell soak monitor. Example: python shell-soak.py PID --ping 'my-shell ping'
Probe commands are argv strings, without shell expansion. Use only a read-only
main-loop ping. --stress runs an explicitly supplied test action on each tick.
Use a separate test instance. No automatic restarts or monitor power changes.
"""
import argparse, json, pathlib, shlex, subprocess, time, datetime, os, shutil
P=pathlib.Path
parser=argparse.ArgumentParser(description=__doc__)
parser.add_argument("pid",type=int)
parser.add_argument("--seconds",type=float,default=36000)
parser.add_argument("--interval",type=float,default=30)
parser.add_argument("--ping",type=shlex.split)
parser.add_argument("--stress",type=shlex.split)
parser.add_argument("--log",default="soak-"+time.strftime("%Y%m%d-%H%M%S")+".jsonl")
a=parser.parse_args()
if not (0<a.seconds<1e8 and .1<=a.interval<1e8): parser.error("invalid duration or interval")
root=P("/proc")/str(a.pid)
def stats():
    fields=(root/"stat").read_text().rsplit(")",1)[1].split()
    if fields[0]=="Z": raise ProcessLookupError()
    return fields[19],(int(fields[11])+int(fields[12]))/os.sysconf("SC_CLK_TCK")
def probe(cmd,monitor=False):
    start=time.monotonic()
    try:
        r=subprocess.run(cmd,stdin=subprocess.DEVNULL,stdout=subprocess.PIPE if monitor else subprocess.DEVNULL,stderr=subprocess.DEVNULL,timeout=2)
        if r.returncode: return "exit "+str(r.returncode)
        if monitor:
            return [[m.get("name"),m.get("dpmsStatus")] for m in json.loads(r.stdout)]
        return round(1000*(time.monotonic()-start),2)
    except subprocess.TimeoutExpired: return "timeout"
    except (OSError,ValueError,TypeError,AttributeError) as e: return type(e).__name__
identity,cpu=stats()
clock=time.monotonic
previous=clock()
start=time.clock_gettime(time.CLOCK_BOOTTIME)
def elapsed(): return time.clock_gettime(time.CLOCK_BOOTTIME)-start
next_action=next_sample=0
errors=actions=0
samples=[]
hypr=shutil.which("hyprctl")
with open(a.log,"x",buffering=1) as log:
    def record(data):
        data.update(at=datetime.datetime.now().astimezone().isoformat(),seconds=round(elapsed(),2))
        print(json.dumps(data),file=log)
    record(dict(pid=a.pid,stress=bool(a.stress),ping=bool(a.ping),hyprctl=bool(hypr)))
    reason="finished"
    try:
        while elapsed()<a.seconds:
            now=clock()
            if now>=next_sample:
                token,current=stats()
                if token!=identity: raise ProcessLookupError()
                row=dict(cpu_pct=round(100*(current-cpu)/(now-previous),2) if samples else None,
                         threads=len(list((root/"task").iterdir())),fds=len(list((root/"fd").iterdir())),actions=actions)
                previous,cpu=now,current
                for line in (root/"smaps_rollup").read_text().splitlines():
                    key,_,value=line.partition(":")
                    if key in ("Pss","Rss","Private_Dirty","Anonymous","Swap"):
                        row[key+"_KiB"]=int(value.split()[0])
                if hypr: row["outputs"]=probe([hypr,"-j","monitors"],True)
                if a.ping: row["ping_ms"]=probe(a.ping)
                errors+=int(any(isinstance(v,str) for v in row.values()))
                samples.append(row)
                record(row.copy())
                next_sample=now+(max(5,a.interval) if a.stress else a.interval)
            if a.stress and clock()>=next_action and elapsed()<a.seconds:
                if stats()[0]!=identity: raise ProcessLookupError()
                next_action=clock()+a.interval
                result=probe(a.stress)
                actions+=1
                if isinstance(result,str):
                    record(dict(action_error=result))
                    errors+=1
                    a.stress=None
            time.sleep(max(0,min(a.seconds-elapsed(),next_sample-clock(),next_action-clock() if a.stress else 60)))
    except KeyboardInterrupt: reason="interrupted"
    except OSError as exc:
        reason="target lost or inaccessible: "+type(exc).__name__
        errors+=1
    summary=dict(reason=reason,samples=len(samples),errors=errors,actions=actions,log=a.log)
    for k in ("Pss_KiB","Anonymous_KiB","threads","fds","cpu_pct","ping_ms"):
        values=[r[k] for r in samples if isinstance(r.get(k),(float,int))]
        if values: summary[k+"_first_peak_last"]=[values[0],max(values),values[-1]]
    record(summary)
    print(json.dumps(summary,indent=2))
raise SystemExit(int(bool(errors)))
