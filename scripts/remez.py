"""Rational minimax approximation P(x)/Q(x) by the Remez exchange algorithm.

Requires mpmath (pip install mpmath).
"""
from mpmath import mp, mpf


def cheb_row(t, degree):
    """[T_0(t), ..., T_degree(t)]"""
    row = [mpf(1), t]
    for _ in range(2, degree + 1):
        row.append(2 * t * row[-1] - row[-2])
    return row[:degree + 1]


def clenshaw(c, t):
    b1 = b2 = mpf(0)
    for ck in reversed(c[1:]):
        b1, b2 = ck + 2 * t * b1 - b2, b1
    return c[0] + t * b1 - b2


def solve_reference(ts, fs, ws, m, n, grid):
    """Solve f_i - P(t_i)/Q(t_i) = (-1)^i E w_i on the reference points."""
    N = m + n + 2
    V = mp.matrix([cheb_row(t, m) for t in ts])
    C = mp.matrix([cheb_row(t, n) for t in ts])

    # Columns m+1.. of the full QR factor are orthogonal to every P,
    # which eliminates P and leaves A q = E B q, of size n+1.
    basis, _ = mp.qr(V)
    Z = mp.matrix([[basis[i, j] for i in range(N)] for j in range(m + 1, N)])
    A = Z * mp.diag(fs) * C
    B = Z * mp.diag([(-1) ** i * ws[i] for i in range(N)]) * C
    M = mp.inverse(B) * A
    if n == 0:
        eigs, vecs = [M[0, 0]], mp.matrix([[1]])
    else:
        eigs, vecs = mp.eig(M)

    # Only an eigenpair whose Q has no zero on the interval is usable.
    good = []
    for k, E in enumerate(eigs):
        if abs(mp.im(E)) > mp.sqrt(mp.eps) * abs(E):
            continue
        q = [mp.re(vecs[j, k]) for j in range(n + 1)]
        if q[0] == 0:
            continue
        q = [qj / q[0] for qj in q]           # normalise: q_0 = 1
        if all(clenshaw(q, t) > 0 for t in grid):
            good.append((abs(mp.re(E)), mp.re(E), q))
    if not good:
        raise RuntimeError("No pole-free solution. Try other degrees or a narrower interval.")
    _, E, q = min(good, key=lambda g: g[0])

    rhs = mp.matrix([(fs[i] - (-1) ** i * E * ws[i]) * clenshaw(q, ts[i])
                     for i in range(N)])
    # Consistent overdetermined system: solve the first m+1 rows.
    p = mp.lu_solve(V[:m + 1, :], rhs[:m + 1, :])
    return [p[j] for j in range(m + 1)], q, E


def golden_max(g, a, b, iters=40):
    r = (mp.sqrt(5) - 1) / 2
    c, d = b - r * (b - a), a + r * (b - a)
    gc, gd = g(c), g(d)
    for _ in range(iters):
        if gc > gd:
            b, d, gd = d, c, gc
            c = b - r * (b - a)
            gc = g(c)
        else:
            a, c, gc = c, d, gd
            d = a + r * (b - a)
            gd = g(d)
    return (c, gc) if gc > gd else (d, gd)


def find_extrema(err, grid):
    """One refined extremum for each constant-sign run of the error."""
    values = [err(t) for t in grid]
    peaks, best = [], 0
    for i in range(1, len(grid) + 1):
        if i == len(grid) or (values[i] >= 0) != (values[best] >= 0):
            peaks.append(best)
            best = i
        elif abs(values[i]) > abs(values[best]):
            best = i

    result = []
    for k in peaks:
        sign = 1 if values[k] >= 0 else -1
        lo, hi = grid[max(k - 1, 0)], grid[min(k + 1, len(grid) - 1)]
        t, v = golden_max(lambda s: sign * err(s), lo, hi)
        if v < abs(values[k]):                # e.g. maximum at an endpoint
            t, v = grid[k], abs(values[k])
        result.append((t, sign * v))
    return result


def select(ext, N):
    """Reduce to N extrema, keeping alternation and the largest error."""
    ext = list(ext)
    while len(ext) > N:
        k = min(range(len(ext)), key=lambda i: abs(ext[i][1]))
        if len(ext) == N + 1:
            del ext[0 if abs(ext[0][1]) < abs(ext[-1][1]) else -1]
        elif k in (0, len(ext) - 1):
            del ext[k]
        else:
            j = k - 1 if abs(ext[k - 1][1]) < abs(ext[k + 1][1]) else k + 1
            del ext[min(j, k):max(j, k) + 1]
    return ext


def remez(f, a, b, m, n, relative=False, dps=50, tol=1e-8,
          max_iter=40, grid_size=None, verbose=False):
    """Minimax approximation of f on [a, b] with deg P = m, deg Q = n.

    f must accept and return mpmath numbers. relative=True minimises
    |f - r| / |f| (f must have no zero on [a, b]).
    Returns (r, p, q, error). p and q are Chebyshev coefficients in
    t = (2x - a - b) / (b - a).
    """
    with mp.workdps(dps):
        a, b = mpf(a), mpf(b)
        N = m + n + 2
        G = grid_size or 25 * N
        grid = [-mp.cos(mp.pi * i / (G - 1)) for i in range(G)]
        to_x = lambda t: (a + b) / 2 + (b - a) / 2 * t
        value = lambda t: f(to_x(t))
        weight = (lambda t: abs(value(t))) if relative else (lambda t: mpf(1))
        ts = [-mp.cos(mp.pi * i / (N - 1)) for i in range(N)]

        for it in range(1, max_iter + 1):
            p, q, E = solve_reference(ts, [value(t) for t in ts],
                                      [weight(t) for t in ts], m, n, grid)
            err = lambda t: (value(t) - clenshaw(p, t) / clenshaw(q, t)) / weight(t)
            ext = find_extrema(err, grid)
            hi = max(abs(e) for _, e in ext)
            if hi < mpf(10) ** (-dps + 10):
                break                          # f is (numerically) exact
            if len(ext) < N:
                raise RuntimeError(
                    f"Only {len(ext)} alternations, need {N}. The problem may be "
                    "degenerate (even/odd f?); try changing m or n.")
            ext = select(ext, N)
            lo = min(abs(e) for _, e in ext)
            if verbose:
                print(f"iter {it:2d}  |E|={mp.nstr(abs(E), 8)}  "
                      f"max={mp.nstr(hi, 8)}  spread={mp.nstr((hi - lo) / hi, 3)}")
            if (hi - lo) / hi < tol:
                break
            ts = [t for t, _ in ext]
        else:
            raise RuntimeError("Did not converge; raise max_iter or dps.")

    def r(x):
        with mp.workdps(dps):
            t = (2 * mpf(x) - a - b) / (b - a)
            return clenshaw(p, t) / clenshaw(q, t)

    return r, p, q, hi


if __name__ == "__main__":
    r, p, q, error = remez(mp.lambertw, 2, 3, 8, 8, verbose=True)
    print("p =", [float(c) for c in p])
    print("q =", [float(c) for c in q])
    print("max error =", float(error))
