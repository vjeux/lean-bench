/-!
# simp

Stresses `simp`:

1. plain first-order rewriting on a large term: bubble sort by rewriting (after
   `tests/elab_bench/simp_bubblesort_256.lean` in the Lean 4 repository),
2. the same rewriting driven by local hypotheses, which simp tries in sequence
   instead of looking them up in its discrimination tree (after `simp_local.lean`),
3. AC-normalization of large sums with permutation lemmas (ordered rewriting),
4. many small goals closed by the default simp set (lemma lookup, `simp` arith
   simprocs, congruence),
5. `simp_all` on a context of 48 chained equations.
-/

set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 0

namespace BubbleSort

inductive V where | a | b
open V

axiom L : Type
axiom N : Type
axiom z : N
axiom s : N → N
axiom nil : L
axiom f : V → L → L
axiom iter : N → (L → L) → (L → L)

axiom swap {xs : L} : f b (f a xs) = f a (f b xs)
axiom iter_zero {g : L → L} {x : L} : iter z g x = g x
axiom iter_succ {i : N} {g : L → L} {x : L} : iter (s i) g x = iter i g (iter i g x)

/-- `iter steps g` applies `g` 2^8 = 256 times. -/
noncomputable def steps : N := s (s (s (s (s (s (s (s z)))))))

/-- 256 `b`s followed by 256 `a`s, sorted by rewriting with `swap`. -/
theorem sorted :
    iter steps (f b) (iter steps (f a) nil) = iter steps (f a) (iter steps (f b) nil) := by
  simp (maxSteps := 100000000) only [swap, iter_zero, iter_succ, steps]

end BubbleSort

namespace LocalHyps

axiom L : Type
axiom N : Type
axiom V : Type
axiom z : N
axiom s : N → N
axiom nil : L
axiom f : V → L → L
axiom iter : N → (L → L) → (L → L)
axiom a : V
axiom b : V
axiom c1 : V
axiom c2 : V
axiom c3 : V
axiom c4 : V
axiom c5 : V
axiom c6 : V
axiom c7 : V
axiom c8 : V
axiom c9 : V
axiom c10 : V
axiom c11 : V
axiom c12 : V
axiom c13 : V
axiom c14 : V
axiom c15 : V
axiom c16 : V

axiom swap {xs : L} : f b (f a xs) = f a (f b xs)
axiom iter_zero {g : L → L} {x : L} : iter z g x = g x
axiom iter_succ {i : N} {g : L → L} {x : L} : iter (s i) g x = iter i g (iter i g x)

noncomputable def steps : N := s (s (s (s (s (s (s z))))))

theorem sorted
    (h1 : f c1 = f c2) (h2 : f c2 = f c3) (h3 : f c3 = f c4) (h4 : f c4 = f c5)
    (h5 : f c5 = f c6) (h6 : f c6 = f c7) (h7 : f c7 = f c8) (h8 : f c8 = f c9)
    (h9 : f c9 = f c10) (h10 : f c10 = f c11) (h11 : f c11 = f c12) (h12 : f c12 = f c13)
    (h13 : f c13 = f c14) (h14 : f c14 = f c15) (h15 : f c15 = f c16)
    (h : c16 = b) :
    iter steps (f c1) (iter steps (f a) nil) = iter steps (f a) (iter steps (f b) nil) := by
  simp (maxSteps := 100000000) [swap, iter_zero, iter_succ, steps, *]

end LocalHyps

namespace AC

theorem sum_rev_40 (x0 x1 x2 x3 x4 x5 x6 x7 x8 x9 x10 x11 x12 x13 x14 x15 x16 x17 x18 x19
    x20 x21 x22 x23 x24 x25 x26 x27 x28 x29 x30 x31 x32 x33 x34 x35 x36 x37 x38 x39 : Nat) :
    x0 + x1 + x2 + x3 + x4 + x5 + x6 + x7 + x8 + x9 + x10 + x11 + x12 + x13 + x14 + x15 + x16 +
      x17 + x18 + x19 + x20 + x21 + x22 + x23 + x24 + x25 + x26 + x27 + x28 + x29 + x30 + x31 +
      x32 + x33 + x34 + x35 + x36 + x37 + x38 + x39 =
    x39 + x38 + x37 + x36 + x35 + x34 + x33 + x32 + x31 + x30 + x29 + x28 + x27 + x26 + x25 +
      x24 + x23 + x22 + x21 + x20 + x19 + x18 + x17 + x16 + x15 + x14 + x13 + x12 + x11 + x10 +
      x9 + x8 + x7 + x6 + x5 + x4 + x3 + x2 + x1 + x0 := by
  simp only [Nat.add_comm, Nat.add_left_comm]

theorem mul_sum_rev_16 (x0 x1 x2 x3 x4 x5 x6 x7 x8 x9 x10 x11 x12 x13 x14 x15 : Nat) :
    x0 * x1 + x2 * x3 + x4 * x5 + x6 * x7 + x8 * x9 + x10 * x11 + x12 * x13 + x14 * x15 =
    x15 * x14 + x13 * x12 + x11 * x10 + x9 * x8 + x7 * x6 + x5 * x4 + x3 * x2 + x1 * x0 := by
  simp only [Nat.add_comm, Nat.add_assoc, Nat.mul_comm]

theorem int_poly (a b c d e f g h : Int) :
    (a + b) * (c + d) + (e + f) * (g + h) =
    h * f + g * f + h * e + g * e + d * b + c * b + d * a + c * a := by
  simp only [Int.mul_add, Int.add_comm, Int.add_left_comm, Int.add_assoc, Int.mul_comm]

end AC

namespace DefaultSet

variable (xs ys zs : List Nat) (a b c : Nat) (p : Nat → Bool)

example : (xs ++ ys ++ zs).length = zs.length + ys.length + xs.length := by simp; omega
example : (xs.map (· + 1)).length = xs.length := by simp
example : (xs.reverse ++ ys.reverse).reverse = ys ++ xs := by simp
example : ((a :: xs).map (· * 2)).head? = some (a * 2) := by simp
example : (xs.filter p).length ≤ xs.length := by simp [List.length_filter_le]
example : (List.replicate a b).length = a := by simp
example : (xs.map id).reverse.reverse = xs := by simp
example : (xs ++ []).length + 0 = xs.length := by simp
example : ([a, b, c].map (· + 0)).sum = a + b + c := by simp; omega
example : (xs.zip ys).length = min xs.length ys.length := by simp
example : (List.range a).length = a := by simp
example : (xs.take a).length ≤ a := by simp; omega
example : (xs.drop a).length = xs.length - a := by simp
example : xs.reverse.length = xs.length := by simp
example (_h : a = b) : (a :: xs).length = (b :: xs).length := by simp
example : (if a = a then xs else ys) = xs := by simp
example : (xs.map (fun x => x + a)).map (fun x => x - a) = xs := by simp [Function.comp_def]
example : (a + b) * 0 + c * 1 + 0 = c := by simp
example : (a * 2 + 3 * a) % 1 = 0 := by simp [Nat.mod_one]
example : (12345678901234567890 * 98765432109876543210 + 17) % 1000000007 = 774706397 := by simp
example : (xs ++ ys = []) ↔ (xs = [] ∧ ys = []) := by simp
example : (xs.map (· * 0)).all (· == 0) = true := by simp
example : ∀ x ∈ xs.map (fun _ => a), x = a := by simp
example : (xs.contains a || true) = true := by simp
example (h : xs = []) : (xs ++ ys).length = ys.length := by simp [h]

end DefaultSet

namespace SimpAll

/-- `simp_all` on a context of 48 equations that each mention the previous one. -/
theorem chain (y0 y1 y2 y3 y4 y5 y6 y7 y8 y9 y10 y11 y12 y13 y14 y15 y16 y17 y18 y19 y20 y21 y22
    y23 y24 y25 y26 y27 y28 y29 y30 y31 y32 y33 y34 y35 y36 y37 y38 y39 y40 y41 y42 y43 y44 y45 y46
    y47 y48 : Nat)
    (h0 : y0 = 0) (h1 : y1 = y0 + 1) (h2 : y2 = y1 + 2) (h3 : y3 = y2 + 3) (h4 : y4 = y3 + 4)
    (h5 : y5 = y4 + 5) (h6 : y6 = y5 + 6) (h7 : y7 = y6 + 7) (h8 : y8 = y7 + 8) (h9 : y9 = y8 + 9)
    (h10 : y10 = y9 + 10) (h11 : y11 = y10 + 11) (h12 : y12 = y11 + 12) (h13 : y13 = y12 + 13)
    (h14 : y14 = y13 + 14) (h15 : y15 = y14 + 15) (h16 : y16 = y15 + 16) (h17 : y17 = y16 + 17)
    (h18 : y18 = y17 + 18) (h19 : y19 = y18 + 19) (h20 : y20 = y19 + 20) (h21 : y21 = y20 + 21)
    (h22 : y22 = y21 + 22) (h23 : y23 = y22 + 23) (h24 : y24 = y23 + 24) (h25 : y25 = y24 + 25)
    (h26 : y26 = y25 + 26) (h27 : y27 = y26 + 27) (h28 : y28 = y27 + 28) (h29 : y29 = y28 + 29)
    (h30 : y30 = y29 + 30) (h31 : y31 = y30 + 31) (h32 : y32 = y31 + 32) (h33 : y33 = y32 + 33)
    (h34 : y34 = y33 + 34) (h35 : y35 = y34 + 35) (h36 : y36 = y35 + 36) (h37 : y37 = y36 + 37)
    (h38 : y38 = y37 + 38) (h39 : y39 = y38 + 39) (h40 : y40 = y39 + 40) (h41 : y41 = y40 + 41)
    (h42 : y42 = y41 + 42) (h43 : y43 = y42 + 43) (h44 : y44 = y43 + 44) (h45 : y45 = y44 + 45)
    (h46 : y46 = y45 + 46) (h47 : y47 = y46 + 47) (h48 : y48 = y47 + 48) :
    y48 = 1176 := by
  simp_all

end SimpAll
