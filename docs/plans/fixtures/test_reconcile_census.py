import importlib.util, tempfile, subprocess, json, unittest, copy, pathlib, sys
P=pathlib.Path(__file__).with_name('reconcile-census.py')
s=importlib.util.spec_from_file_location('reconcile',P); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)
A='a'*64; B='b'*64; C='c'*64
ROWS=[dict(path='core::a',kappa=A,status='translated',embedded=B),dict(path='core::b',kappa=B,status='residue',embedded=C,blocked=['x','y']),dict(path='core::c',kappa=C,status='residue',cause='z')]
SUMMARY=dict(bodies=3,translated=1,residue=2,module={'ptr':dict(bodies=3,translated=1,residue=2)},embedding=dict(bodies=2,embedded=2,evaluable=1,blocked=1))
class Measure(unittest.TestCase):
 def test_valid(self):
  r=m.measure(SUMMARY,{'ptr':ROWS});self.assertEqual(r['errors'],[]);self.assertEqual(r['without_embedding_stamp'][0]['kappa'],C);self.assertEqual(r['blocker_incidences'],{'x':1,'y':1})
 def test_duplicate(self):
  r=copy.deepcopy(ROWS);r[2]['kappa']=A;self.assertTrue(any('duplicate kappa' in e for e in m.measure(SUMMARY,{'ptr':r})['errors']))
 def test_missing(self): self.assertTrue(m.measure(SUMMARY,{})['errors'])
 def test_unexpected(self): self.assertIn('unexpected register module: stray',m.measure(SUMMARY,{'ptr':ROWS,'stray':[]})['errors'])
 def test_invalid_digest(self):
  r=copy.deepcopy(ROWS);r[0]['embedded']='bad';self.assertRaises(ValueError,m.measure,SUMMARY,{'ptr':r})
 def test_duplicate_blockers(self):
  r=copy.deepcopy(ROWS);r[1]['blocked']=['x','x'];self.assertRaises(ValueError,m.measure,SUMMARY,{'ptr':r})
 def test_unstamped_blocker(self):
  r=copy.deepcopy(ROWS);r[2]['blocked']=['x'];self.assertTrue(any('blockers without embedding' in e for e in m.measure(SUMMARY,{'ptr':r})['errors']))
 def test_bad_count(self):
  q=copy.deepcopy(SUMMARY);q['bodies']=True;self.assertRaises(ValueError,m.measure,q,{'ptr':ROWS})
class Git(unittest.TestCase):
 def setUp(self):
  self.t=tempfile.TemporaryDirectory();self.addCleanup(self.t.cleanup);self.repo=pathlib.Path(self.t.name)
  self.git('init','-q');self.git('config','user.name','Test');self.git('config','user.email','test@example.invalid')
  for scope in ('core','std'):
   root=self.repo/'crates/uorust'/scope;root.mkdir(parents=True)
   (root/'frontier.toml').write_text('toolchain="1.97.1"\ninstantiation="u32"\nbodies=3\ntranslated=1\nresidue=2\n[module.ptr]\nbodies=3\ntranslated=1\nresidue=2\n[embedding]\nbodies=2\nembedded=2\nevaluable=1\nblocked=1\n')
   (root/'ptr.toml').write_text(''.join('[[fn]]\n'+''.join(f'{k}={json.dumps(v)}\n' for k,v in row.items()) for row in ROWS))
  self.commit()
 def git(self,*a): return subprocess.check_output(['git','-C',str(self.repo),*a],stderr=subprocess.STDOUT).decode().strip()
 def commit(self): self.git('add','.');self.git('commit','-qm','fixture')
 def run_tool(self,ref='HEAD'): return subprocess.run([sys.executable,str(P),'--repo',str(self.repo),'--ref',ref],capture_output=True,text=True)
 def test_valid(self):
  r=self.run_tool();self.assertEqual(r.returncode,0,r.stderr);j=json.loads(r.stdout);self.assertEqual(j['commit'],self.git('rev-parse','HEAD'));self.assertEqual(len(j['scopes']['core']['without_embedding_stamp']),1)
 def test_dirty(self):
  (self.repo/'crates/uorust/core/ptr.toml').write_text('broken');self.assertEqual(self.run_tool().returncode,0)
 def test_bad_ref(self):self.assertEqual(self.run_tool('not-a-ref').returncode,2)
 def test_bad_toml(self):
  (self.repo/'crates/uorust/core/ptr.toml').write_text('[');self.commit();self.assertEqual(self.run_tool().returncode,2)
 def test_missing_rows(self):
  (self.repo/'crates/uorust/core/ptr.toml').unlink();self.commit();self.assertEqual(self.run_tool().returncode,1)
if __name__=='__main__': unittest.main(verbosity=2)
