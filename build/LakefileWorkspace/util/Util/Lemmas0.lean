import Util.Data

namespace Util

theorem lem0_0 (x y : Nat) (h : x + 8 ≤ y) : double x + 16 ≤ double y := by
  simp [double]; omega

theorem eval0_1 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 3) (.lit 9))).eval = n + 27 := by
  simp [Expr.eval]

theorem lem0_2 (x y : Nat) (h : x + 7 ≤ y) : double x + 14 ≤ double y := by
  simp [double]; omega

theorem eval0_3 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 4) (.lit 6))).eval = n + 24 := by
  simp [Expr.eval]

theorem lem0_4 (x y : Nat) (h : x + 5 ≤ y) : double x + 10 ≤ double y := by
  simp [double]; omega

theorem eval0_5 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 5) (.lit 1))).eval = n + 5 := by
  simp [Expr.eval]

theorem lem0_6 (x y : Nat) (h : x + 3 ≤ y) : double x + 6 ≤ double y := by
  simp [double]; omega

theorem eval0_7 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 3) (.lit 5))).eval = n + 15 := by
  simp [Expr.eval]

theorem lem0_8 (x y : Nat) (h : x + 2 ≤ y) : double x + 4 ≤ double y := by
  simp [double]; omega

theorem eval0_9 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 2) (.lit 7))).eval = n + 14 := by
  simp [Expr.eval]

theorem lem0_10 (x y : Nat) (h : x + 2 ≤ y) : double x + 4 ≤ double y := by
  simp [double]; omega

theorem eval0_11 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 5) (.lit 7))).eval = n + 35 := by
  simp [Expr.eval]

end Util
