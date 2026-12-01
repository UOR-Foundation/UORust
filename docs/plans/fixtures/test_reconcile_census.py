import importlib.util, tempfile, subprocess, json, unittest, copy, pathlib, sys
P=pathlib.Path(__file__).with_name('reconcile-census.py')
s=importlib.util.spec_from_file_location('reconcile',P); m=importlib.util.module_from_spec(s); s.loader.exec_module(m)
A='a'*64; B='b'*64; C='c'*64
ROWS=[dict(path='core::a',kappa=A,status='translated',embedded=B),dict(path='core::b',kappa=B,status='residue',embedded=C,blocked=['x','y']),dict(path='core::c',kappa=C,status='residue',cause='z')]
SUMMARY=dict(bodies=3,translated=1,residue=2,module={'ptr':dict(bodies=3,translated=1,residue=2)},embedding=dict(bodies=3,embedded=2,evaluable=1,blocked=1))
# embedding.bodies is every kappa the rows record, stamped or not (generator: kappas.len()).
class Measure(unittest.TestCase):
 def test_valid(self):
  r=m.measure(SUMMARY,{'ptr':ROWS});self.assertEqual(r['errors'],[]);self.assertEqual(r['without_embedding_stamp'][0]['kappa'],C);self.assertEqual(r['blocker_incidences'],{'x':1,'y':1})
 def test_duplicate(self):
  # The generator counts the embedding by kappa (mir/core.rs summarize_register):
  # rows sharing a kappa are one body; the duplicate is reported, not an error.
  r=copy.deepcopy(ROWS)+[dict(path='core::a#2',kappa=A,status='translated',embedded=B)];q=copy.deepcopy(SUMMARY);q['bodies']=4;q['translated']=2;q['module']['ptr']=dict(bodies=4,translated=2,residue=2)
  x=m.measure(q,{'ptr':r});self.assertEqual(x['errors'],[]);self.assertEqual(x['totals']['bodies'],4);self.assertEqual(x['kappas']['embedded'],2)
  self.assertEqual([[d['path'] for d in g['rows']] for g in x['duplicate_kappas']],[['core::a','core::a#2']]);self.assertEqual(x['duplicate_kappas'][0]['extra_rows'],1)
 def test_duplicate_conflicting_digest(self):
  r=copy.deepcopy(ROWS)+[dict(path='core::a#2',kappa=A,status='translated',embedded=C)];q=copy.deepcopy(SUMMARY);q['bodies']=4;q['translated']=2;q['module']['ptr']=dict(bodies=4,translated=2,residue=2)
  self.assertTrue(any('conflicting embedding digests' in e for e in m.measure(q,{'ptr':r})['errors']))
 def test_duplicate_blockers_union(self):
  # One kappa blocked by the union of its rows' constructs, counted once.
  r=copy.deepcopy(ROWS)+[dict(path='core::b#2',kappa=B,status='residue',embedded=C,blocked=['y','w'])];q=copy.deepcopy(SUMMARY);q['bodies']=4;q['residue']=3;q['module']['ptr']=dict(bodies=4,translated=1,residue=3)
  x=m.measure(q,{'ptr':r});self.assertEqual(x['errors'],[]);self.assertEqual(x['blocker_incidences'],{'w':1,'x':1,'y':1})
 def test_unstamped_row_of_stamped_kappa(self):
  # generator unembedded(): a row is unembedded only if no row of its kappa is stamped.
  r=copy.deepcopy(ROWS)+[dict(path='core::a#2',kappa=A,status='translated')];q=copy.deepcopy(SUMMARY);q['bodies']=4;q['translated']=2;q['module']['ptr']=dict(bodies=4,translated=2,residue=2)
  x=m.measure(q,{'ptr':r});self.assertEqual(x['errors'],[]);self.assertEqual([d['kappa'] for d in x['without_embedding_stamp']],[C])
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
   (root/'frontier.toml').write_text('toolchain="1.97.1"\ninstantiation="u32"\nbodies=3\ntranslated=1\nresidue=2\n[module.ptr]\nbodies=3\ntranslated=1\nresidue=2\n[embedding]\nbodies=3\nembedded=2\nevaluable=1\nblocked=1\n')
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
 def test_retracted_ignored(self):
  # The generator skips retracted.toml (queue::RETRACTED) whatever it holds.
  (self.repo/'crates/uorust/core/retracted.toml').write_text('[[fn]]\npath="core::r"\nkappa="%s"\nstatus="residue"\n'%('d'*64));self.commit();r=self.run_tool();self.assertEqual(r.returncode,0,r.stdout+r.stderr)
 def test_missing_rows(self):
  (self.repo/'crates/uorust/core/ptr.toml').unlink();self.commit();self.assertEqual(self.run_tool().returncode,1)
if __name__=='__main__': unittest.main(verbosity=2)
