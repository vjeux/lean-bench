import LakeParallel.A18
import LakeParallel.A19

/-! Layer B module 9. -/

namespace LakeParallel.B9

def g (n : Nat) : Nat := A18.f n + A19.f n

theorem g_mono {a b : Nat} (h : a ≤ b) : g a ≤ g b := by
  have := A18.f_mono h
  have := A19.f_mono h
  unfold g; omega

theorem g_inj {a b : Nat} (h : g a = g b) : a = b := by
  unfold g A18.f A19.f at h; omega

theorem table_lengths (m : Nat) : (A18.table m).length + (A19.table m).length = 2 * m := by
  rw [A18.table_length, A19.table_length]; omega

def merged (m : Nat) : List Nat := A18.table m ++ A19.table m

theorem merged_length (m : Nat) : (merged m).length = 2 * m := by
  simp only [merged, List.length_append, A18.table_length, A19.table_length]; omega

theorem points (p : A18.Point) (q : A19.Point) (h : p.x = q.x) (h' : p.y = q.y) :
    p.norm + q.norm = (p.x * p.x) * 2 + (2 + 3) * p.y := by
  unfold A18.Point.norm A19.Point.norm
  rw [h, h']; omega

theorem total : (((shapes 2 30).map Shape.size).sum + ((shapes 3 30).map Shape.size).sum) =
    21275 := by decide

section Block0

theorem total_0 : ((shapes 7 43).map Shape.size).sum = 45647 := by decide

theorem sumTo_0 : sumTo 1321 = 873181 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 5) (h₃ : x ≥ 5) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 7 * n + 5

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 7 43) : s.size = 301 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 4 49).map Shape.size).sum = 53416 := by decide

theorem sumTo_1 : sumTo 1251 = 783126 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 4 = b * 4 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 4 * y ≤ z) (h₂ : z < 4 * 4 + 1) (h₃ : x ≥ 1) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 4)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 4 * n + 1

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 4 49) : s.size = 196 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 5 33).map Shape.size).sum = 17534 := by decide

theorem sumTo_2 : sumTo 1502 = 1128753 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 18, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 5 * n + 8

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 5 33) : s.size = 165 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 5 40).map Shape.size).sum = 33238 := by decide

theorem sumTo_3 : sumTo 1090 = 594595 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 9) (h₃ : x ≥ 9) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 5 * n + 9

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 5 40) : s.size = 200 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 6 46).map Shape.size).sum = 51018 := by decide

theorem sumTo_4 : sumTo 1579 = 1247410 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 6 * n + 8

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 6 46) : s.size = 276 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 6 33).map Shape.size).sum = 19085 := by decide

theorem sumTo_5 : sumTo 1443 = 1041846 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 19, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 6 * n + 10

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 6 33) : s.size = 198 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 6 40).map Shape.size).sum = 35611 := by decide

theorem sumTo_6 : sumTo 1342 = 901153 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 6 = b * 6 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 6 * y ≤ z) (h₂ : z < 6 * 4 + 5) (h₃ : x ≥ 5) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 6)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 6 * n + 5

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 6 40) : s.size = 240 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 7 36).map Shape.size).sum = 25824 := by decide

theorem sumTo_7 : sumTo 1051 = 552826 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 7 * n + 12

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 7 36) : s.size = 252 := by subst h; rfl

end Block7


end LakeParallel.B9
