import sys
from dbfly_v1 import DbflyV1, DbflyHttpError

ts = sys.argv[1]
c_ecom = f"c_ecom_{ts}"
reader = DbflyV1().as_token(f"tk_ord_{ts}")
ecom_admin = DbflyV1().as_token(f"tk_ecom_{ts}")

row = reader.row("get", {"cluster": c_ecom, "db": "sales", "tb": "orders", "row": 1})
assert row["fields"]["qty"]["Int"] == 3

blocked_write = False
try:
    reader.field("up", {"cluster": c_ecom, "db": "sales", "tb": "orders", "row": 1, "col": "qty", "val": {"Int": 99}})
except DbflyHttpError as e:
    blocked_write = (e.code == 403)
assert blocked_write

blocked_table = False
try:
    reader.row("get", {"cluster": c_ecom, "db": "sales", "tb": "invoices", "row": 1})
except DbflyHttpError as e:
    blocked_table = (e.code == 403)
assert blocked_table

pre = ecom_admin.schema("precheck", {
    "cluster": c_ecom, "db": "sales",
    "schema": {"version": 5, "tables": [{"name": "orders", "columns": [{"name": "sku", "col_type": "int"}]}]}
})
assert pre["safe"] is False

ecom_admin.col("migrate", {"cluster": c_ecom, "db": "sales", "tb": "orders", "from": "qty", "to": "qty_str", "type": "text"})
scan = reader.col("scan", {"cluster": c_ecom, "db": "sales", "tb": "orders", "col": "qty_str"})
assert scan["entries"][0][1]["Text"] == "3"

print("[Python v1] PASS (Table-level Read + 403 on Write & other Table + Precheck & Migrate)")
