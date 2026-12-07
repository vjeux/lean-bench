import LakeParallel.A16
import LakeParallel.A17

/-! Layer B module 8. -/

namespace LakeParallel.B8

def g (n : Nat) : Nat := A16.f n + A17.f n

theorem g_mono {a b : Nat} (h : a ≤ b) : g a ≤ g b := by
  have := A16.f_mono h
  have := A17.f_mono h
  unfold g; omega

theorem g_inj {a b : Nat} (h : g a = g b) : a = b := by
  unfold g A16.f A17.f at h; omega

theorem table_lengths (m : Nat) : (A16.table m).length + (A17.table m).length = 2 * m := by
  rw [A16.table_length, A17.table_length]; omega

def merged (m : Nat) : List Nat := A16.table m ++ A17.table m

theorem merged_length (m : Nat) : (merged m).length = 2 * m := by
  simp only [merged, List.length_append, A16.table_length, A17.table_length]; omega

theorem points (p : A16.Point) (q : A17.Point) (h : p.x = q.x) (h' : p.y = q.y) :
    p.norm + q.norm = (p.x * p.x) * 2 + (9 + 10) * p.y := by
  unfold A16.Point.norm A17.Point.norm
  rw [h, h']; omega

theorem total : (((shapes 9 30).map Shape.size).sum + ((shapes 10 30).map Shape.size).sum) =
    39965 := by decide

section Block0

theorem total_0 : ((shapes 6 44).map Shape.size).sum = 43115 := by decide

theorem sumTo_0 : sumTo 1633 = 1334161 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 3) (h₃ : x ≥ 3) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 6 * n + 3

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 6 44) : s.size = 264 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 3 39).map Shape.size).sum = 23452 := by decide

theorem sumTo_1 : sumTo 1247 = 778128 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 3 = b * 3 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 3 * y ≤ z) (h₂ : z < 3 * 4 + 9) (h₃ : x ≥ 9) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 3)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 3 * n + 9

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 3 39) : s.size = 117 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 7 48).map Shape.size).sum = 54592 := by decide

theorem sumTo_2 : sumTo 1022 = 522753 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 4) (h₃ : x ≥ 4) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 7 * n + 4

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 7 48) : s.size = 336 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 4 30).map Shape.size).sum = 12385 := by decide

theorem sumTo_3 : sumTo 1389 = 965355 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 9) (h₃ : x ≥ 9) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 4 * n + 9

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 4 30) : s.size = 120 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 4 44).map Shape.size).sum = 37719 := by decide

theorem sumTo_4 : sumTo 1806 = 1631721 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 4 * n + 10

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 4 44) : s.size = 176 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 4 47).map Shape.size).sum = 45202 := by decide

theorem sumTo_5 : sumTo 1893 = 1792671 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 4 * n + 8

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 4 47) : s.size = 188 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 2 32).map Shape.size).sum = 13209 := by decide

theorem sumTo_6 : sumTo 1523 = 1160526 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 6) (h₃ : x ≥ 6) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 2 * n + 6

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 2 32) : s.size = 64 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 8 44).map Shape.size).sum = 48871 := by decide

theorem sumTo_7 : sumTo 1603 = 1285606 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 8 = b * 8 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 8 * y ≤ z) (h₂ : z < 8 * 4 + 3) (h₃ : x ≥ 3) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 8)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 8 * n + 3

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 8 44) : s.size = 352 := by subst h; rfl

end Block7


end LakeParallel.B8
