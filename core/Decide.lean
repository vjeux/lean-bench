/-!
# decide / kernel reduction

Stresses evaluation by reduction: `decide` (the elaborator evaluates the `Decidable`
instance with `whnf`, then the kernel re-checks the result) and `decide +kernel` (the
kernel alone evaluates it): structural recursion compiled to recursors, `Nat` literal
arithmetic, `Fin` quantifiers, list functions and `DecidableEq` instances.
-/

set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 0

namespace Primes

/-- No divisor of `p` in `2..m`. -/
def noDivisorUpTo (p : Nat) : Nat → Bool
  | 0 => true
  | 1 => true
  | m + 1 => p % (m + 1) != 0 && noDivisorUpTo p m

def isPrime (p : Nat) : Bool := 2 ≤ p && noDivisorUpTo p (p - 1)

theorem prime_7919 : isPrime 7919 = true := by decide +kernel
theorem prime_20011 : isPrime 20011 = true := by decide +kernel
theorem prime_2003 : isPrime 2003 = true := by decide

/-- Count primes below `n`. -/
def primeCount : Nat → Nat
  | 0 => 0
  | n + 1 => primeCount n + if isPrime n then 1 else 0

theorem primeCount_600 : primeCount 600 = 109 := by decide +kernel

end Primes

namespace FinQuant

theorem mul_comm_fin : ∀ a b : Fin 40, a * b = b * a := by decide
theorem add_assoc_fin : ∀ a b c : Fin 16, a + b + c = a + (b + c) := by decide
theorem distrib_fin : ∀ a b c : Fin 20, a * (b + c) = a * b + a * c := by decide +kernel

end FinQuant

namespace Lists

def insert (x : Nat) : List Nat → List Nat
  | [] => [x]
  | y :: ys => if x ≤ y then x :: y :: ys else y :: insert x ys

def isort : List Nat → List Nat
  | [] => []
  | x :: xs => insert x (isort xs)

def lcg (seed : Nat) : Nat → List Nat
  | 0 => []
  | n + 1 => (seed % 1000) :: lcg ((seed * 1103515245 + 12345) % 2147483648) n

theorem isort_sorted :
    let l := isort (lcg 42 300)
    (l.zip l.tail).all (fun (a, b) => a ≤ b) = true := by decide +kernel

theorem isort_eq :
    isort [31, 41, 59, 26, 53, 58, 97, 93, 23, 84, 62, 64, 33, 83, 27, 95, 2, 88, 41, 97, 16,
      93, 99, 37, 51, 5, 82, 9, 74, 94, 45, 92, 30, 78, 16, 40, 62, 86, 20, 89] =
    [2, 5, 9, 16, 16, 20, 23, 26, 27, 30, 31, 33, 37, 40, 41, 41, 45, 51, 53, 58, 59, 62, 62,
      64, 74, 78, 82, 83, 84, 86, 88, 89, 92, 93, 93, 94, 95, 97, 97, 99] := by decide

def collatz : Nat → Nat → Nat
  | 0, _ => 0
  | fuel + 1, n => if n ≤ 1 then 0 else 1 + collatz fuel (if n % 2 == 0 then n / 2 else 3 * n + 1)

theorem collatz_bound : (List.range 600).all (fun n => collatz 200 n < 150) = true := by
  decide +kernel

end Lists
