import LakeParallel.Base

/-! Layer A module 5. -/

namespace LakeParallel.A5

def f (n : Nat) : Nat := 7 * n + 10

theorem f_mono {a b : Nat} (h : a ≤ b) : f a ≤ f b := by unfold f; omega

theorem f_inj {a b : Nat} (h : f a = f b) : a = b := by unfold f at h; omega

def table (m : Nat) : List Nat := (List.range m).map f

theorem table_length (m : Nat) : (table m).length = m := by simp [table]

theorem mem_table {m x : Nat} (h : x ∈ table m) : 10 ≤ x := by
  simp only [table, List.mem_map] at h
  obtain ⟨n, _, rfl⟩ := h
  unfold f; omega

theorem total : ((shapes 7 30).map Shape.size).sum = 16300 := by decide

theorem shapes_length : (shapes 7 30).length = 30 := by simp [shapes]

theorem arith (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by omega

theorem lists (xs ys : List Nat) : (xs ++ ys.map f).length = xs.length + ys.length := by simp

structure Point where
  x : Nat
  y : Nat
  label : String
  deriving Repr, BEq, DecidableEq, Hashable, Ord

def Point.norm (p : Point) : Nat := p.x * p.x + 7 * p.y

theorem norm_mono (p q : Point) (hx : p.x ≤ q.x) (hy : p.y ≤ q.y) : p.norm ≤ q.norm := by
  unfold Point.norm
  have := Nat.mul_le_mul hx hx
  omega

theorem sumTo_f (n : Nat) : sumTo n + f n ≤ n * n + 7 * n + 10 := by
  have := sumTo_le n; unfold f; omega

section Block0

theorem total_0 : ((shapes 9 49).map Shape.size).sum = 71011 := by decide

theorem sumTo_0 : sumTo 1982 = 1965153 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 17, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 9 = b * 9 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 9 * y ≤ z) (h₂ : z < 9 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 9)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 9 * n + 12

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 9 49) : s.size = 441 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 9 36).map Shape.size).sum = 29820 := by decide

theorem sumTo_1 : sumTo 1731 = 1499046 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 9 = b * 9 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 9 * y ≤ z) (h₂ : z < 9 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 9)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 9 * n + 12

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 9 36) : s.size = 324 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 7 38).map Shape.size).sum = 31630 := by decide

theorem sumTo_2 : sumTo 1937 = 1876953 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 7 * n + 8

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 7 38) : s.size = 266 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 8 46).map Shape.size).sum = 57402 := by decide

theorem sumTo_3 : sumTo 1917 = 1838403 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 5) (h₃ : x ≥ 5) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 8 * n + 5

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 8 46) : s.size = 368 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 6 48).map Shape.size).sum = 51400 := by decide

theorem sumTo_4 : sumTo 1010 = 510555 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 9) (h₃ : x ≥ 9) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 6 * n + 9

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 6 48) : s.size = 288 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 5 44).map Shape.size).sum = 40372 := by decide

theorem sumTo_5 : sumTo 1605 = 1288815 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 7) (h₃ : x ≥ 7) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 5 * n + 7

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 5 44) : s.size = 220 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 10 40).map Shape.size).sum = 45943 := by decide

theorem sumTo_6 : sumTo 1895 = 1796460 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 10 * n + 10

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 10 40) : s.size = 400 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 10 42).map Shape.size).sum = 46445 := by decide

theorem sumTo_7 : sumTo 1236 = 764466 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 4) (h₃ : x ≥ 4) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 10 * n + 4

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 10 42) : s.size = 420 := by subst h; rfl

end Block7

section Block8

theorem total_8 : ((shapes 10 47).map Shape.size).sum = 64630 := by decide

theorem sumTo_8 : sumTo 1621 = 1314631 := by decide +kernel

theorem fin_mul_8 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_8 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_8 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_8 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_8 (n : Nat) : Nat := 10 * n + 12

theorem lin_inj_8 {a b : Nat} (h : lin_8 a + 8 = lin_8 b + 8) : a = b := by grind [lin_8]

theorem shape_8 (s : Shape) (h : s = .rect 10 47) : s.size = 470 := by subst h; rfl

end Block8

section Block9

theorem total_9 : ((shapes 9 33).map Shape.size).sum = 24134 := by decide

theorem sumTo_9 : sumTo 1062 = 564453 := by decide +kernel

theorem fin_mul_9 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_9 : ∀ a b : Fin 14, a + b * 9 = b * 9 + a := by decide

theorem arith_9 (x y z : Nat) (h₁ : x + 9 * y ≤ z) (h₂ : z < 9 * 4 + 4) (h₃ : x ≥ 4) :
    y ≤ 3 := by
  omega

theorem lists_9 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 9)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_9 (n : Nat) : Nat := 9 * n + 4

theorem lin_inj_9 {a b : Nat} (h : lin_9 a + 9 = lin_9 b + 9) : a = b := by grind [lin_9]

theorem shape_9 (s : Shape) (h : s = .rect 9 33) : s.size = 297 := by subst h; rfl

end Block9

section Block10

theorem total_10 : ((shapes 2 34).map Shape.size).sum = 16952 := by decide

theorem sumTo_10 : sumTo 1545 = 1194285 := by decide +kernel

theorem fin_mul_10 : ∀ a b : Fin 19, a * b = b * a := by decide

theorem fin_add_10 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_10 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 11) (h₃ : x ≥ 11) :
    y ≤ 3 := by
  omega

theorem lists_10 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_10 (n : Nat) : Nat := 2 * n + 11

theorem lin_inj_10 {a b : Nat} (h : lin_10 a + 10 = lin_10 b + 10) : a = b := by grind [lin_10]

theorem shape_10 (s : Shape) (h : s = .rect 2 34) : s.size = 68 := by subst h; rfl

end Block10

section Block11

theorem total_11 : ((shapes 7 30).map Shape.size).sum = 16300 := by decide

theorem sumTo_11 : sumTo 1321 = 873181 := by decide +kernel

theorem fin_mul_11 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_11 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_11 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_11 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_11 (n : Nat) : Nat := 7 * n + 8

theorem lin_inj_11 {a b : Nat} (h : lin_11 a + 11 = lin_11 b + 11) : a = b := by grind [lin_11]

theorem shape_11 (s : Shape) (h : s = .rect 7 30) : s.size = 210 := by subst h; rfl

end Block11

section Block12

theorem total_12 : ((shapes 10 31).map Shape.size).sum = 25555 := by decide

theorem sumTo_12 : sumTo 1919 = 1842240 := by decide +kernel

theorem fin_mul_12 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_12 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_12 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 4) (h₃ : x ≥ 4) :
    y ≤ 3 := by
  omega

theorem lists_12 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_12 (n : Nat) : Nat := 10 * n + 4

theorem lin_inj_12 {a b : Nat} (h : lin_12 a + 12 = lin_12 b + 12) : a = b := by grind [lin_12]

theorem shape_12 (s : Shape) (h : s = .rect 10 31) : s.size = 310 := by subst h; rfl

end Block12

section Block13

theorem total_13 : ((shapes 10 30).map Shape.size).sum = 20755 := by decide

theorem sumTo_13 : sumTo 1438 = 1034641 := by decide +kernel

theorem fin_mul_13 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_13 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_13 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_13 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_13 (n : Nat) : Nat := 10 * n + 12

theorem lin_inj_13 {a b : Nat} (h : lin_13 a + 13 = lin_13 b + 13) : a = b := by grind [lin_13]

theorem shape_13 (s : Shape) (h : s = .rect 10 30) : s.size = 300 := by subst h; rfl

end Block13

section Block14

theorem total_14 : ((shapes 10 37).map Shape.size).sum = 38274 := by decide

theorem sumTo_14 : sumTo 1358 = 922761 := by decide +kernel

theorem fin_mul_14 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_14 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_14 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 7) (h₃ : x ≥ 7) :
    y ≤ 3 := by
  omega

theorem lists_14 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_14 (n : Nat) : Nat := 10 * n + 7

theorem lin_inj_14 {a b : Nat} (h : lin_14 a + 14 = lin_14 b + 14) : a = b := by grind [lin_14]

theorem shape_14 (s : Shape) (h : s = .rect 10 37) : s.size = 370 := by subst h; rfl

end Block14

section Block15

theorem total_15 : ((shapes 7 44).map Shape.size).sum = 45948 := by decide

theorem sumTo_15 : sumTo 1568 = 1230096 := by decide +kernel

theorem fin_mul_15 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_15 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_15 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 11) (h₃ : x ≥ 11) :
    y ≤ 3 := by
  omega

theorem lists_15 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_15 (n : Nat) : Nat := 7 * n + 11

theorem lin_inj_15 {a b : Nat} (h : lin_15 a + 15 = lin_15 b + 15) : a = b := by grind [lin_15]

theorem shape_15 (s : Shape) (h : s = .rect 7 44) : s.size = 308 := by subst h; rfl

end Block15


end LakeParallel.A5
