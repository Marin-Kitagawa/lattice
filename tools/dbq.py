import sqlite3, sys

db = sqlite3.connect(r"target\release\lattice.db")
q = sys.argv[1] if len(sys.argv) > 1 else "select name from sqlite_master where type='table'"
for row in db.execute(q):
    print(row)
