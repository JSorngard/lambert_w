"""This script was used to determine the critical values and terms in the implementation of `lambert_w0_exp()` in this crate."""

from mpmath import *

mp.dps = 100

computed = {}

def sterling1(n, k):
	key = str(n) + "," + str(k)

	if key in computed.keys():
		return computed[key]
	if n == k == 0:
		return 1
	if n > 0 and k == 0:
		return 0
	if k > n:
		return 0
	result = sterling1(n - 1, k - 1) + (n - 1) * sterling1(n - 1, k)
	computed[key] = result
	return result

def term(x, ell, ln=mp.ln, factorial=mp.factorial):
    return ln(x)*sum([factorial(ell)*(-1)**(ell - m)*sterling1(ell, ell - m + 1)*ln(x)**(m - 1)/factorial(m) for m in range(ell+1)])/(factorial(ell)*x**ell)

def w0_exp_approximations(x, num_terms: int):
    match num_terms:
        case 0:
            return x
        case 1:
            return x - ln(x)
        case _other:
            return x - ln(x) + sum([term(x, ell+1) for ell in range(num_terms-1)])

ma = inf
approx_id = 0
while ma > 709.782712893384:
    mi = 700
    ma = 1e18
    m = inf
    i = 0
    m_prev = 0
    while m_prev != m:
        m_prev = m
        m = (mi + ma) / 2
        exact = lambertw(exp(m))
        approx = w0_exp_approximations(m, approx_id)
        if float(approx) != float(exact):
            mi = m
        else:
            ma = m
        i += 1

    print(f"{approx_id + 1} terms gives a critical value of {ma} after {i} iterations")
    approx_id += 1

import sympy as sp
z = sp.symbols('z')
print("term 1 is: z")
print("term 2 is: -log(z)")
for approx_id in range(approx_id - 2):
    print(f"term {approx_id + 3} is: {term(z, approx_id+1, ln=sp.ln, factorial=sp.factorial)}")