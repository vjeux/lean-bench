import LakeParallel.A22
import LakeParallel.A23

/-! Layer B module 11. -/

namespace LakeParallel.B11

def g (n : Nat) : Nat := A22.f n + A23.f n

theorem g_mono {a b : Nat} (h : a ≤ b) : g a ≤ g b := by
  have := A22.f_mono h
  have := A23.f_mono h
  unfold g; omega

theorem g_inj {a b : Nat} (h : g a = g b) : a = b := by
  unfold g A22.f A23.f at h; omega

theorem table_lengths (m : Nat) : (A22.table m).length + (A23.table m).length = 2 * m := by
  rw [A22.table_length, A23.table_length]; omega

def merged (m : Nat) : List Nat := A22.table m ++ A23.table m

theorem merged_length (m : Nat) : (merged m).length = 2 * m := by
  simp only [merged, List.length_append, A22.table_length, A23.table_length]; omega

theorem points (p : A22.Point) (q : A23.Point) (h : p.x = q.x) (h' : p.y = q.y) :
    p.norm + q.norm = (p.x * p.x) * 2 + (6 + 7) * p.y := by
  unfold A22.Point.norm A23.Point.norm
  rw [h, h']; omega

theorem total : (((shapes 6 30).map Shape.size).sum + ((shapes 7 30).map Shape.size).sum) =
    31235 := by decide

section Block0

theorem total_0 : ((shapes 2 34).map Shape.size).sum = 16952 := by decide

theorem sumTo_0 : sumTo 1459 = 1065070 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 2 * n + 8

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 2 34) : s.size = 68 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 6 47).map Shape.size).sum = 51294 := by decide

theorem sumTo_1 : sumTo 1184 = 701520 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 6) (h₃ : x ≥ 6) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 6 * n + 6

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 6 47) : s.size = 282 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 8 34).map Shape.size).sum = 27428 := by decide

theorem sumTo_2 : sumTo 1987 = 1975078 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 17, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 3) (h₃ : x ≥ 3) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 8 * n + 3

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 8 34) : s.size = 272 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 3 43).map Shape.size).sum = 35027 := by decide

theorem sumTo_3 : sumTo 1381 = 954271 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 19, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 3 = b * 3 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 3 * y ≤ z) (h₂ : z < 3 * 4 + 6) (h₃ : x ≥ 6) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 3)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 3 * n + 6

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 3 43) : s.size = 129 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 2 33).map Shape.size).sum = 13277 := by decide

theorem sumTo_4 : sumTo 1102 = 607753 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 4) (h₃ : x ≥ 4) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 2 * n + 4

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 2 33) : s.size = 66 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 6 33).map Shape.size).sum = 19085 := by decide

theorem sumTo_5 : sumTo 1787 = 1597578 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 4) (h₃ : x ≥ 4) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 6 * n + 4

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 6 33) : s.size = 198 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 4 43).map Shape.size).sum = 37547 := by decide

theorem sumTo_6 : sumTo 1097 = 602253 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 6) (h₃ : x ≥ 6) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 4 * n + 6

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 4 43) : s.size = 172 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 8 42).map Shape.size).sum = 41027 := by decide

theorem sumTo_7 : sumTo 1956 = 1913946 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 19, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 2) (h₃ : x ≥ 2) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 8 * n + 2

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 8 42) : s.size = 336 := by subst h; rfl

end Block7


end LakeParallel.B11
