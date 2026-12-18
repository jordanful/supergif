"""Unit tests and an optional cross-check against FAU's bjontegaard package."""
from pathlib import Path
import math
import sys
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import bdrate as bd


class BDTests(unittest.TestCase):
    def setUp(self):
        self.curve = [(1, 95), (1.2, 85), (2.5, 60), (4.4, 49), (7, 15)]

    def test_identity_scale_and_direction(self):
        self.assertEqual(bd.bd_rate(self.curve, self.curve, 1, 7), 0)
        smaller = [(d, s*0.8) for d, s in self.curve]
        self.assertAlmostEqual(bd.bd_rate(self.curve, smaller, 1.11, 6.9), -20)
        self.assertAlmostEqual(bd.bd_rate(smaller, self.curve, 1.11, 6.9), 25)

    def test_partial_interval_and_unequal_grids(self):
        # ln(anchor) = 4 - x. ln(test) = 3 - x/2. On [1,2] the mean
        # difference is -0.25, independently of the placement of samples.
        a = [(x, math.exp(4-x)) for x in [0, 0.6, 1.4, 2]]
        t = [(x, math.exp(3-x/2)) for x in [1, 1.8, 2.5, 3, 7]]
        common = bd.overlap([a, t])
        self.assertEqual(common, (1, 2))
        self.assertAlmostEqual(bd.bd_rate(a, t, *common), 100 * math.expm1(-0.25))
        with self.assertRaises(ValueError):
            bd.bd_rate(a, t, 0.99, 2)

    def test_pareto_reduction(self):
        points = self.curve + [(2.5, 61), (1, 95), (3, 60), (5, 100)]
        self.assertEqual(bd.frontier(points[::-1]), self.curve)
        for point in [(0.1, 0), (-1, 1), (float('nan'), 1)]:
            with self.assertRaises(ValueError):
                bd.frontier([point])

    def test_sparse_and_no_overlap(self):
        self.assertIsNone(bd.overlap([self.curve, self.curve[:3]]))
        self.assertIsNone(bd.overlap([self.curve, [(d+6, s) for d, s in self.curve]]))
        self.assertIsNone(bd.overlap([[], self.curve]))
        self.assertIsNone(bd.overlap([self.curve, [(d+10, s) for d, s in self.curve]]))

    def test_pool_balanced_settings(self):
        clips = {'a': {'A': (2, 4), 'B': (3, 2)}, 'b': {'A': (4, 9)}}
        self.assertEqual(bd.pooled(clips, list(clips)), {'A': (3, 13)})

    def test_equal_weight_ignores_missing_and_checks_narrow_intervals(self):
        records = [
            dict(bd_rate_pct=v, supergif_span_pct=span,
                 common_bd_rate_pct=cv, common_span_pct=cspan)
            for v, span, cv, cspan in [
                (-10, 50, -12, 10), (4, 10, 5, 9), (-3, 8, None, None), (None, None, None, None)
            ]
        ]
        self.assertEqual(bd.summarize(records), dict(
            eligible=3, smaller=2, clip_mean_pct=-3, clip_median_pct=-3,
            wide_eligible=2, wide_mean_pct=-3))
        self.assertEqual(bd.summarize(records, common=True), dict(
            common_eligible=2, common_smaller=1, common_clip_mean_pct=-3.5,
            common_clip_median_pct=-3.5, common_wide_eligible=1, common_wide_mean_pct=-12))
        self.assertIsNone(bd.summarize(records[-1:])['clip_mean_pct'])

    def test_pair_and_shared_support(self):
        settings = {p+str(i): (x+offset, size)
                    for p, offset in [('review-r', 0), ('ff-', 0.25), ('lossy80-', 1), ('gifski-', 2)]
                    for i, (x, size) in enumerate(self.curve)}
        results = bd.compare(settings, 'review-r')
        self.assertEqual(results['FFmpeg']['dssim_min'], 1.25)
        for s in results.values():
            self.assertEqual((s['common_min'], s['common_max']), (3, 7))
            self.assertAlmostEqual(s['common_span_pct'], 100*4/6)
        del settings['gifski-0'], settings['gifski-1']
        sparse = bd.compare(settings, 'review-r')
        self.assertEqual(sparse['gifski']['status'], 'fewer than four points')
        self.assertIsNone(sparse['FFmpeg']['common_bd_rate_pct'])
        self.assertEqual(sparse['FFmpeg']['bd_rate_pct'], results['FFmpeg']['bd_rate_pct'])

    def test_reference_package(self):
        try:
            import bjontegaard as reference
        except ImportError:
            self.skipTest('optional cross-check requires bjontegaard')
        clips, splits = bd.load('RESULTS.csv')
        results = bd.analyze('RESULTS.csv')
        evaluated = 0
        for scope in ['clips', 'groups']:
            for name, scores in results[scope].items():
                if scope == 'groups':
                    names = [c for c in clips if name == 'all' or splits[c] == name]
                    settings = bd.pooled(clips, names)
                else:
                    settings = clips[name]
                for anchor, record in scores.items():
                    if record['status'] != 'ok':
                        continue
                    for field, axis in [('bd_rate_pct', float), ('log_dssim_bd_rate_pct', math.log)]:
                        if record[field] is None:
                            continue
                        args = []
                        for prefix in [bd.ANCHORS[anchor], 'review-r']:
                            curve = bd.frontier(v for k, v in settings.items() if k.startswith(prefix))
                            args.extend(([s for d, s in curve], [axis(d) for d, s in curve]))
                        pct, a, t = reference.bd_rate(*args, method='pchip', min_overlap=0,
                            require_matching_points=False, interpolators=True)
                        self.assertAlmostEqual(record[field], pct, places=8)
                        evaluated += 1
                        if field == 'bd_rate_pct' and record['common_bd_rate_pct'] is not None:
                            lo, hi = record['common_min'], record['common_max']
                            avg = (t.integrate(lo, hi) - a.integrate(lo, hi)) / (hi-lo)
                            self.assertAlmostEqual(record['common_bd_rate_pct'], 100*(10**avg-1), places=8)
                            evaluated += 1
        self.assertGreater(evaluated, 0)
        print(f'Cross-checked {evaluated} integrals against bjontegaard and SciPy.')


if __name__ == '__main__':
    unittest.main()
