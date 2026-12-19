"""The script works out the koefficients used in the region -0.2 to 1 in `lambert_w0`.

There we write W_0(z) as W_00(z) = z - z**2*R(z),
and approximate R with a rational function, P(x)/Q(x), with x = z + 1/4.
The same degree of polynomial are used for both P and Q.

R is interpolated at Chebyshev nodes in t = (s - 1)/(s + 1), with s = sqrt(1 + ez).
The arithmetic used to compute the coefficients is very accurate (using `mpmath`),
but the coefficients are rounded to 64-bit floats before we check the error, as that is what the Rust crate will use."""

import mpmath as mp

mp.mp.dps = 80

lo = mp.mpf(-0.2)
hi = mp.mpf(1)
N = 9
# Useful for 32-bit floats.
#N = 4

def T(z):
    """Transform to t-space"""
    return (mp.sqrt(1 + mp.e*z) - 1)/(mp.sqrt(1 + mp.e*z) + 1)

def Z(t):
    """Transform from t-space"""
    return 4*t/(mp.e*(1 - t)**2)

def f(z):
    """The function we want to approximate,
    R(z) = (z - W(z))/z^2"""
    if z == 0:
        # When z is 0 we want R to be 1 so that our approximation W = z - z^2*R becomes W = z - z^2, the first two terms in the Taylor expansion at 0.
        return mp.mpf(1)
    else:
        return (z - mp.re(mp.lambertw(z)))/z**2

# The interval where we're approximating the funciton, in t-space.
a, b = T(lo), T(hi)

# The total number of Chebyshev nodes:
M = 2*N + 1

S = mp.mpf(1)/4

nodes = []
for k in range(M):
    chebyshev_angle = mp.pi*(2*k + 1)/(2*M)
    node = mp.cos(chebyshev_angle)
    rescaled_node = (b - a)/2*node
    shifted_node = (a + b)/2 + rescaled_node
    mapped_node = Z(shifted_node)
    nodes.append(mapped_node)

A = mp.matrix(M, M)
r = mp.matrix(M, 1)
for i, z in enumerate(nodes):
    fi = f(z)
    for j in range(N + 1):
        A[i, j] = (z + S)**j
    for j in range(1, N + 1):
        A[i, N + j] = -fi*(z + S)**j
    r[i] = fi
x = mp.lu_solve(A, r)
# This precision is not needed as we get the same answer
#x, qr_err = mp.qr_solve(A, r)
P = [float(x[j]) for j in range(N + 1)]
Q = [1.0] + [float(x[N + j]) for j in range(1, N + 1)]

def horner(c, z):
    return mp.polyval([mp.mpf(v) for v in reversed(c)], z)
def rational(p, q, z):
    return horner(p, z)/horner(q, z)

print(f"Rational function of degree [{N}, {N}]")
if min(P + Q) > 0:
    print("🎉 All coefficients are positive!")
else:
    print("⚠️ There are negative coefficients!")
print(f"{P = }")
print(f"{Q = }")

num_error_test_points = 10000
err = -mp.inf
for k in range(num_error_test_points + 1):
    z = Z(a + (b - a)*mp.mpf(k)/num_error_test_points)
    approximation = rational(P, Q, z + S)
    expected = f(z)
    relative_error = abs((approximation - expected)*z/(1 - z*expected))
    err = max(err, relative_error)

print(f"Largest relative error: {float(err)}")
print(f"That error is {float(err*2**53)}*2^(-53) and {float(err*2**24)}*2^(-24)")
