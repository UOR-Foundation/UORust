"""Formula checksum, canonical rendering and release custody controls."""
import copy
from pathlib import Path
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parent))
import proposal_formula as f


class Formula(unittest.TestCase):
    def setUp(self):
        self.e = dict(tag='v0.5.0', release=7, tagObject='a'*40, source='b'*40,
                      sums=''.join('c'*64+'  '+name+'\n' for name in sorted(f.ARCHIVES | {'platforms.json'})))
        self.workspace = dict(repository='https://github.com/'+f.REPO,
                              homepage='https://uor-foundation.github.io/UORust/',
                              license='MIT OR Apache-2.0')
        self.crate = dict(name='uorust', description='Checked project: description')
        sums = f.sums_table(self.e['sums'])
        sums['SHA256SUMS'] = f.sha256(self.e['sums'].encode())
        self.release = dict(id=7, tag_name='v0.5.0', draft=False, prerelease=False,
                            published_at='2026-12-03T00:00:00Z',
                            assets=[dict(name=name,id=i+1,state='uploaded',digest='sha256:'+digest)
                                    for i,(name,digest) in enumerate(sums.items())])
        self.ref = dict(ref='refs/tags/v0.5.0',object=dict(type='tag',sha='a'*40))
        self.tag = dict(sha='a'*40,tag='v0.5.0',object=dict(type='commit',sha='b'*40))

    def get(self, path):
        return {'/releases/latest':self.release,'/git/ref/tags/v0.5.0':self.ref,
                '/git/tags/'+'a'*40:self.tag}[path]

    def test_published(self):
        f.verify_published(self.e,self.get)

    def test_missing_or_wrong_digest(self):
        self.release['assets'][0]['digest'] = None
        with self.assertRaisesRegex(ValueError,'unverified published asset'):
            f.verify_published(self.e,self.get)

    def test_moved_tag(self):
        self.ref['object']['sha']='d'*40
        with self.assertRaisesRegex(ValueError,'tag moved'):
            f.verify_published(self.e,self.get)

    def test_draft_or_stale_release(self):
        for mutation in (dict(draft=True),dict(id=8),dict(prerelease=True)):
            before=copy.deepcopy(self.release)
            self.release.update(mutation)
            with self.assertRaisesRegex(ValueError,'current published'):
                f.verify_published(self.e,self.get)
            self.release=before

    def test_inventory(self):
        with self.assertRaises(ValueError):
            f.sums_table(self.e['sums']+self.e['sums'].splitlines()[0]+'\n')
        with self.assertRaises(ValueError):
            f.sums_table(self.e['sums'].split('\n',1)[1])

    def test_render_exact_four_targets(self):
        raw=f.render(self.workspace,self.crate,self.e)
        self.assertEqual(raw.count(b'sha256 "'),4)
        self.assertEqual(raw.count(b'https://github.com/UOR-Foundation/UORust/releases/download/v0.5.0/'),4)
        with self.assertRaises(ValueError):
            f.render(dict(self.workspace,repository='https://wrong.invalid'),self.crate,self.e)


if __name__=='__main__':
    unittest.main()
