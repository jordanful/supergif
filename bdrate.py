#!/usr/bin/env python3
"""BD-rate for equal-duration GIFs, from RESULTS.csv. No encoder or GIF cache needed."""
import argparse
import csv
import math
from pathlib import Path
from statistics import fmean, median

# The anchor in each pair is an encoder's entire measured size/DSSIM frontier.
ANCHORS = {'FFmpeg': 'ff-', 'gifsicle lossy80': 'lossy80-', 'gifski': 'gifski-'}
MIN_POINTS = 4
NARROW_PCT = 10


def frontier(points):
    """Return (DSSIM, bytes) in increasing error order, dropping ties and dominated points."""
    result = []
    for error, size in sorted(points):
        if not math.isfinite(error) or error < 0 or not math.isfinite(size) or size <= 0:
            raise ValueError(f'invalid rate-distortion point {(error, size)}')
        if not result or size < result[-1][1]:
            result.append((error, size))
    return result


def _endpoint(h0, h1, slope0, slope1):
    # A one-sided derivative limited to preserve the sign of the first secant.
    value = ((2*h0 + h1)*slope0 - h0*slope1) / (h0 + h1)
    if value * slope0 <= 0:
        return 0.0
    if slope0 * slope1 < 0 and abs(value) > 3*abs(slope0):
        return 3*slope0
    return value


def _pchip_slopes(x, y):
    widths = [b - a for a, b in zip(x, x[1:])]
    secants = [(b - a)/h for a, b, h in zip(y, y[1:], widths)]
    slopes = [_endpoint(*widths[:2], *secants[:2])]
    for h0, h1, s0, s1 in zip(widths, widths[1:], secants, secants[1:]):
        if s0*s1 <= 0:
            slopes.append(0.0)
        else:
            w0, w1 = 2*h1 + h0, h1 + 2*h0
            slopes.append((w0 + w1) / (w0/s0 + w1/s1))
    slopes.append(_endpoint(widths[-1], widths[-2], secants[-1], secants[-2]))
    return slopes


def _integral(curve, lo, hi):
    """Exact integral of the PCHIP of ln(bytes), including partial end segments."""
    x = [d for d, _ in curve]
    y = [math.log(size) for _, size in curve]
    slopes = _pchip_slopes(x, y)
    areas = []
    for i, (left, right) in enumerate(zip(x, x[1:])):
        a, b = max(left, lo), min(right, hi)
        if a >= b:
            continue
        h = right - left
        dy = y[i+1] - y[i]
        # Hermite coefficients in t = (DSSIM - left) / h.
        c0, c1 = y[i], h*slopes[i]
        c2 = 3*dy - 2*c1 - h*slopes[i+1]
        c3 = -2*dy + c1 + h*slopes[i+1]

        def primitive(t):
            return t*(c0 + t*(c1/2 + t*(c2/3 + t*c3/4)))

        areas.append(h*(primitive((b-left)/h) - primitive((a-left)/h)))
    return math.fsum(areas)


def bd_rate(anchor, test, lo, hi):
    """Percent change in test size vs anchor at equal distortion on a shared interval."""
    if min(len(anchor), len(test)) < MIN_POINTS:
        raise ValueError('insufficient frontier points')
    if not max(anchor[0][0], test[0][0]) <= lo < hi <= min(anchor[-1][0], test[-1][0]):
        raise ValueError('empty or extrapolated interval')
    return 100 * math.expm1((_integral(test, lo, hi) - _integral(anchor, lo, hi)) / (hi-lo))


def overlap(curves):
    if any(len(c) < MIN_POINTS for c in curves):
        return None
    lo, hi = max(c[0][0] for c in curves), min(c[-1][0] for c in curves)
    return (lo, hi) if lo < hi else None


def compare(points, prefix):
    """Score all anchors for one clip or one pooled curve per encoder."""
    def select(start):
        return frontier(v for k, v in points.items() if k.startswith(start))

    test = select(prefix)
    anchors = {label: select(start) for label, start in ANCHORS.items()}
    shared = overlap([test, *anchors.values()])
    results = {}
    for name, anchor in anchors.items():
        pair = overlap([test, anchor])
        status = 'ok'
        if min(len(test), len(anchor)) < MIN_POINTS:
            status = 'fewer than four points'
        elif not pair:
            status = 'no overlap'
        result = dict(status=status, supergif_points=len(test), anchor_points=len(anchor),
                      dssim_min=None, dssim_max=None, supergif_span_pct=None,
                      bd_rate_pct=None, log_dssim_bd_rate_pct=None,
                      common_min=None, common_max=None, common_span_pct=None, common_bd_rate_pct=None)
        if pair:
            lo, hi = pair
            result.update(dssim_min=lo, dssim_max=hi,
                          supergif_span_pct=100*(hi-lo)/(test[-1][0]-test[0][0]),
                          bd_rate_pct=bd_rate(anchor, test, lo, hi))
            # Sensitivity check. Log error gives equal weight to equal error ratios.
            if min(test[0][0], anchor[0][0]) > 0:
                def log_axis(curve):
                    return [(math.log(d), size) for d, size in curve]
                result['log_dssim_bd_rate_pct'] = bd_rate(
                    log_axis(anchor), log_axis(test), math.log(lo), math.log(hi))
        if shared:
            result.update(common_min=shared[0], common_max=shared[1],
                          common_span_pct=100*(shared[1]-shared[0])/(test[-1][0]-test[0][0]),
                          common_bd_rate_pct=bd_rate(anchor, test, *shared))
        results[name] = result
    return results


def load(path):
    clips, splits, digests = {}, {}, {}
    with Path(path).open(newline='') as source:
        for row in csv.DictReader(source):
            name, method = row['clip'], row['method']
            if digests.setdefault(name, row['sha256_prefix']) != row['sha256_prefix']:
                raise ValueError(f'mismatched input digest for {name}')
            if splits.setdefault(name, row['split']) != row['split']:
                raise ValueError(f'mismatched split for {name}')
            settings = clips.setdefault(name, {})
            if method in settings:
                raise ValueError(f'duplicate {name} / {method}')
            settings[method] = float(row['dssim_x1000']), int(row['bytes'])
    if not clips:
        raise ValueError('empty measurement file')
    return clips, splits


def pooled(clips, names):
    # One point per setting measured on *every* clip, before dominance filtering.
    settings = set.intersection(*(set(clips[c]) for c in names))
    return {k: (fmean(clips[c][k][0] for c in names), sum(clips[c][k][1] for c in names))
            for k in settings}


def summarize(records, common=False):
    """Average eligible per-clip results, leaving missing comparisons out entirely."""
    field = 'common_bd_rate_pct' if common else 'bd_rate_pct'
    span = 'common_span_pct' if common else 'supergif_span_pct'
    valid = [r[field] for r in records if r[field] is not None]
    wide = [r[field] for r in records if r[field] is not None and r[span] >= NARROW_PCT]
    stats = dict(eligible=len(valid), smaller=sum(v < 0 for v in valid),
                 clip_mean_pct=fmean(valid) if valid else None,
                 clip_median_pct=median(valid) if valid else None,
                 wide_eligible=len(wide), wide_mean_pct=fmean(wide) if wide else None)
    return {('common_' if common else '')+k: v for k, v in stats.items()}


def analyze(source, prefix='review-r'):
    clips, splits = load(source)
    individual = {name: compare(points, prefix) for name, points in clips.items()}
    groups = {'all': list(clips)}
    for split in ('development', 'holdout'):
        names = [name for name in clips if splits[name] == split]
        if names:
            groups[split] = names
    summaries = {}
    for group, names in groups.items():
        scores = compare(pooled(clips, names), prefix)
        for baseline, score in scores.items():
            records = [individual[c][baseline] for c in names]
            score.update(total=len(names), **summarize(records), **summarize(records, common=True))
        summaries[group] = scores
    return dict(groups=summaries, clips=individual, splits=splits)


def export(results, output):
    with Path(output).open('w', newline='') as dest:
        fields = ['scope', 'name', 'anchor', *results['groups']['all']['FFmpeg']]
        writer = csv.DictWriter(dest, fieldnames=fields, lineterminator='\n')
        writer.writeheader()
        for scope in ('groups', 'clips'):
            for name, scores in results[scope].items():
                for anchor, record in scores.items():
                    writer.writerow(dict(scope=scope, name=name, anchor=anchor, **record))


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--csv', default='RESULTS.csv')
    parser.add_argument('--output', default='BD_RATE.csv')
    parser.add_argument('--prefix', default='review-r')
    args = parser.parse_args()
    results = analyze(args.csv, args.prefix)
    export(results, args.output)
    for anchor, score in results['groups']['all'].items():
        print(anchor, score)
