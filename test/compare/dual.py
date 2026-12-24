from collections import Counter
from tempfile import TemporaryDirectory
import os
import shlex
from fields import split
from compare import normalized
from vectors import flows
from execute import settings, invoke


def run():
    js, rs = settings()
    od = (shlex.join([os.getenv("NODE","node"),"../compare/od.mjs"]), js[1])
    counts = {"original":Counter(), "od":Counter()}
    with TemporaryDirectory() as tmp:
        for name,flow in flows.items():
            right=normalized(invoke(*rs,flow,tmp))
            for label,cmd in [("original",js),("od",od)]:
                left=normalized(invoke(*cmd,flow,tmp,native=True))
                blocked=False
                for (step,_),a,b in zip(flow,left,right,strict=True):
                    tag,note=split(name,step,a,b)
                    if blocked:
                        tag,note="missing","prerequisite unavailable"
                    blocked |= tag=="missing" or (step in ("login","control") and tag=="fail")
                    counts[label][tag]+=1
                    print(label,name,step,a.get("status"),b.get("status"),tag,note,flush=True)
    for k,v in counts.items():
        print(k,dict(v))
    return int(any(set(v)-{"exact","fixture"} for v in counts.values()))


if __name__=="__main__":
    raise SystemExit(run())
