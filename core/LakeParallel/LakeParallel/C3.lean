import LakeParallel.B9
import LakeParallel.B10
import LakeParallel.B11

/-! Layer C module 3. -/

namespace LakeParallel.C3

def h (n : Nat) : Nat := B9.g n + B10.g n + B11.g n

theorem h_mono {a b : Nat} (hab : a ≤ b) : h a ≤ h b := by
  have := B9.g_mono hab
  have := B10.g_mono hab
  have := B11.g_mono hab
  unfold h; omega

theorem merged_lengths (m : Nat) :
    (B9.merged m).length + (B10.merged m).length + (B11.merged m).length = 6 * m := by
  rw [B9.merged_length, B10.merged_length, B11.merged_length]; omega

theorem h_ge (n : Nat) : 6 * n ≤ h n := by
  simp only [h, B9.g, B10.g, B11.g, A18.f, A19.f, A20.f, A21.f, A22.f, A23.f]; omega

section Block0

theorem total_0 : ((shapes 10 36).map Shape.size).sum = 31926 := by decide

theorem sumTo_0 : sumTo 1371 = 940506 := by decide +kernel

theorem fin_mul_0 : ∀ a b : Fin 16, a * b = b * a := by decide

theorem fin_add_0 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_0 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 12) (h₃ : x ≥ 12) :
    y ≤ 3 := by
  omega

theorem lists_0 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_0 (n : Nat) : Nat := 10 * n + 12

theorem lin_inj_0 {a b : Nat} (h : lin_0 a + 0 = lin_0 b + 0) : a = b := by grind [lin_0]

theorem shape_0 (s : Shape) (h : s = .rect 10 36) : s.size = 360 := by subst h; rfl

end Block0

section Block1

theorem total_1 : ((shapes 2 49).map Shape.size).sum = 47092 := by decide

theorem sumTo_1 : sumTo 1549 = 1200475 := by decide +kernel

theorem fin_mul_1 : ∀ a b : Fin 21, a * b = b * a := by decide

theorem fin_add_1 : ∀ a b : Fin 14, a + b * 2 = b * 2 + a := by decide

theorem arith_1 (x y z : Nat) (h₁ : x + 2 * y ≤ z) (h₂ : z < 2 * 4 + 5) (h₃ : x ≥ 5) :
    y ≤ 3 := by
  omega

theorem lists_1 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 2)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_1 (n : Nat) : Nat := 2 * n + 5

theorem lin_inj_1 {a b : Nat} (h : lin_1 a + 1 = lin_1 b + 1) : a = b := by grind [lin_1]

theorem shape_1 (s : Shape) (h : s = .rect 2 49) : s.size = 98 := by subst h; rfl

end Block1

section Block2

theorem total_2 : ((shapes 5 39).map Shape.size).sum = 27430 := by decide

theorem sumTo_2 : sumTo 1723 = 1485226 := by decide +kernel

theorem fin_mul_2 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_2 : ∀ a b : Fin 14, a + b * 5 = b * 5 + a := by decide

theorem arith_2 (x y z : Nat) (h₁ : x + 5 * y ≤ z) (h₂ : z < 5 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_2 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 5)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_2 (n : Nat) : Nat := 5 * n + 10

theorem lin_inj_2 {a b : Nat} (h : lin_2 a + 2 = lin_2 b + 2) : a = b := by grind [lin_2]

theorem shape_2 (s : Shape) (h : s = .rect 5 39) : s.size = 195 := by subst h; rfl

end Block2

section Block3

theorem total_3 : ((shapes 10 44).map Shape.size).sum = 54987 := by decide

theorem sumTo_3 : sumTo 1505 = 1133265 := by decide +kernel

theorem fin_mul_3 : ∀ a b : Fin 22, a * b = b * a := by decide

theorem fin_add_3 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_3 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 4) (h₃ : x ≥ 4) :
    y ≤ 3 := by
  omega

theorem lists_3 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_3 (n : Nat) : Nat := 10 * n + 4

theorem lin_inj_3 {a b : Nat} (h : lin_3 a + 3 = lin_3 b + 3) : a = b := by grind [lin_3]

theorem shape_3 (s : Shape) (h : s = .rect 10 44) : s.size = 440 := by subst h; rfl

end Block3

section Block4

theorem total_4 : ((shapes 9 35).map Shape.size).sum = 29732 := by decide

theorem sumTo_4 : sumTo 1770 = 1567335 := by decide +kernel

theorem fin_mul_4 : ∀ a b : Fin 20, a * b = b * a := by decide

theorem fin_add_4 : ∀ a b : Fin 14, a + b * 9 = b * 9 + a := by decide

theorem arith_4 (x y z : Nat) (h₁ : x + 9 * y ≤ z) (h₂ : z < 9 * 4 + 8) (h₃ : x ≥ 8) :
    y ≤ 3 := by
  omega

theorem lists_4 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 9)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_4 (n : Nat) : Nat := 9 * n + 8

theorem lin_inj_4 {a b : Nat} (h : lin_4 a + 4 = lin_4 b + 4) : a = b := by grind [lin_4]

theorem shape_4 (s : Shape) (h : s = .rect 9 35) : s.size = 315 := by subst h; rfl

end Block4

section Block5

theorem total_5 : ((shapes 7 30).map Shape.size).sum = 16300 := by decide

theorem sumTo_5 : sumTo 1521 = 1157481 := by decide +kernel

theorem fin_mul_5 : ∀ a b : Fin 17, a * b = b * a := by decide

theorem fin_add_5 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_5 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 10) (h₃ : x ≥ 10) :
    y ≤ 3 := by
  omega

theorem lists_5 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_5 (n : Nat) : Nat := 7 * n + 10

theorem lin_inj_5 {a b : Nat} (h : lin_5 a + 5 = lin_5 b + 5) : a = b := by grind [lin_5]

theorem shape_5 (s : Shape) (h : s = .rect 7 30) : s.size = 210 := by subst h; rfl

end Block5

section Block6

theorem total_6 : ((shapes 10 43).map Shape.size).sum = 54557 := by decide

theorem sumTo_6 : sumTo 1838 = 1690041 := by decide +kernel

theorem fin_mul_6 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_6 : ∀ a b : Fin 14, a + b * 10 = b * 10 + a := by decide

theorem arith_6 (x y z : Nat) (h₁ : x + 10 * y ≤ z) (h₂ : z < 10 * 4 + 13) (h₃ : x ≥ 13) :
    y ≤ 3 := by
  omega

theorem lists_6 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 10)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_6 (n : Nat) : Nat := 10 * n + 13

theorem lin_inj_6 {a b : Nat} (h : lin_6 a + 6 = lin_6 b + 6) : a = b := by grind [lin_6]

theorem shape_6 (s : Shape) (h : s = .rect 10 43) : s.size = 430 := by subst h; rfl

end Block6

section Block7

theorem total_7 : ((shapes 7 46).map Shape.size).sum = 54162 := by decide

theorem sumTo_7 : sumTo 1443 = 1041846 := by decide +kernel

theorem fin_mul_7 : ∀ a b : Fin 23, a * b = b * a := by decide

theorem fin_add_7 : ∀ a b : Fin 14, a + b * 7 = b * 7 + a := by decide

theorem arith_7 (x y z : Nat) (h₁ : x + 7 * y ≤ z) (h₂ : z < 7 * 4 + 13) (h₃ : x ≥ 13) :
    y ≤ 3 := by
  omega

theorem lists_7 (xs ys : List Nat) :
    ((xs ++ ys).map (· * 7)).length = ys.length + xs.length := by
  simp only [List.length_map, List.length_append]; omega

def lin_7 (n : Nat) : Nat := 7 * n + 13

theorem lin_inj_7 {a b : Nat} (h : lin_7 a + 7 = lin_7 b + 7) : a = b := by grind [lin_7]

theorem shape_7 (s : Shape) (h : s = .rect 7 46) : s.size = 322 := by subst h; rfl

end Block7


end LakeParallel.C3
