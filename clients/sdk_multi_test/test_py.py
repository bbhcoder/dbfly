import json, sys
from dbfly import DbflyClient

dbfly = DbflyClient()
cid = sys.argv[1]
sensors = dbfly.cluster(cid).db("iot").table("sensors")

sensors.row(1).add_field("temp", {"Int": 22})
sensors.row(2).add_field("temp", {"Int": 28})
sensors.migrate_field("temp", "temp_f", "float")

scan = sensors.scan_column("temp_f")
assert len(scan["entries"]) == 2
assert scan["entries"][0][1]["Float"] == 22.0
print("[Python SDK] PASS (Multi-row migrateField + Columnar Scan):", json.dumps(scan))
