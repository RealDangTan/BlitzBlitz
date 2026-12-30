"""Gài dữ liệu cho mac-linux.sh: một người dùng đã qua màn chào và một việc hẹn vào phút tới. In ra giờ hẹn, giây từ 1970."""
import datetime
import json
import sqlite3
import sys
import time

now = int(time.time())
due = (now // 60 + 2) * 60
when = datetime.datetime.fromtimestamp(due)
day = when.date().isoformat()
db = sqlite3.connect(sys.argv[1])
stamp = f"{now * 1000:013}-00000-thu"


def put(kind, id, body):
    for field, value in body.items():
        db.execute("INSERT OR REPLACE INTO cells(kind, id, field, value, stamp) VALUES(?,?,?,?,?)", (kind, id, field, json.dumps(value), stamp))


put("me", "me", {"created": now * 1000, "name": "An", "face": "meo", "onboarded": now * 1000, "samples_settled": True})
put("task", "thu-1", {"created": now * 1000, "title": "Gọi cho khách lúc này", "plan": {"start": day, "end": day}, "time": when.hour * 60 + when.minute})
put("task", "thu-2", {"created": now * 1000, "title": "Mua cà phê", "plan": {"start": day, "end": day}})
db.commit()
print(due)
