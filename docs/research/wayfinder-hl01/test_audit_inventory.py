import copy
import tempfile
import unittest
from pathlib import Path
from audit_inventory import NAMES, RECEIPTS, analyze, pinned_json, blob, unique_pairs, verify_snapshot, sha

class Tests(unittest.TestCase):
    def setUp(self):
        self.inv = {'subset':{'chunks':208,'inventory':[{'chunk':n,'main_rs_sha256':f'{i//2:064x}','cargo_toml_sha256':f'{i:064x}'} for i,n in enumerate(NAMES)]},'outputs':dict.fromkeys(RECEIPTS,'x')}
        self.receipts={n:{k:{'exit':0,'stdout_sha256':'a'*64} for k in NAMES} for n in RECEIPTS}
    def test_positive(self):
        r=analyze(self.inv,self.receipts)
        self.assertEqual((r['unique_sources'],r['unique_source_manifest_pairs'],r['historical_comparisons']),(104,208,3120))
        self.assertFalse(r['reuse_authority'])
    def test_missing_receipt(self):
        self.receipts.pop(next(iter(RECEIPTS)))
        with self.assertRaises(ValueError): analyze(self.inv,self.receipts)
    def test_missing_chunk(self):
        self.receipts[next(iter(RECEIPTS))].pop(NAMES[0])
        with self.assertRaises(ValueError): analyze(self.inv,self.receipts)
    def test_wrong_output(self):
        self.receipts['outputs-base-r2.json'][NAMES[0]]['stdout_sha256']='b'*64
        with self.assertRaises(ValueError): analyze(self.inv,self.receipts)
    def test_nonzero(self):
        self.receipts['outputs-base-r2.json'][NAMES[0]]['exit']=1
        with self.assertRaises(ValueError): analyze(self.inv,self.receipts)
    def test_bool_exit(self):
        self.receipts['outputs-base-r2.json'][NAMES[0]]['exit']=False
        with self.assertRaises(ValueError): analyze(self.inv,self.receipts)
    def test_reordered_inventory(self):
        self.inv['subset']['inventory'].reverse()
        with self.assertRaises(ValueError): analyze(self.inv,self.receipts)
    def test_duplicate_key(self):
        with self.assertRaises(ValueError): unique_pairs([('k',1),('k',2)])
    def test_pinned_blob(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d); (p/'a').write_bytes(b'{}')
            self.assertEqual(pinned_json(p,'a',blob(b'{}'))[0],{})
            with self.assertRaises(ValueError): pinned_json(p,'a','0'*40)
    def test_snapshot(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d); h=sha(b'x')
            inv={'snapshot':{'package_files_sha256':{},'workspace_cargo_toml_sha256':h,'cargo_lock_sha256':h},'subset':{'inventory':[]}}
            (p/'Cargo.toml').write_bytes(b'x'); (p/'Cargo.lock').write_bytes(b'x')
            self.assertEqual(verify_snapshot(p,inv)['listed_files_verified'],2)
            (p/'Cargo.lock').write_bytes(b'y')
            with self.assertRaises(ValueError): verify_snapshot(p,inv)
            (p/'Cargo.lock').unlink(); (p/'Cargo.lock').symlink_to(p/'Cargo.toml')
            with self.assertRaises(ValueError): verify_snapshot(p,inv)
            (p/'Cargo.lock').unlink()
            with self.assertRaises(FileNotFoundError): verify_snapshot(p,inv)

if __name__ == '__main__': unittest.main()
