import Util.Data

namespace Util

theorem lem2_0 (x y : Nat) (h : x + 4 ≤ y) : double x + 8 ≤ double y := by
  simp [double]; omega

theorem eval2_1 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 4) (.lit 8))).eval = n + 32 := by
  simp [Expr.eval]

theorem lem2_2 (x y : Nat) (h : x + 5 ≤ y) : double x + 10 ≤ double y := by
  simp [double]; omega

theorem eval2_3 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 6) (.lit 8))).eval = n + 48 := by
  simp [Expr.eval]

theorem lem2_4 (x y : Nat) (h : x + 6 ≤ y) : double x + 12 ≤ double y := by
  simp [double]; omega

theorem eval2_5 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 7) (.lit 10))).eval = n + 70 := by
  simp [Expr.eval]

theorem lem2_6 (x y : Nat) (h : x + 2 ≤ y) : double x + 4 ≤ double y := by
  simp [double]; omega

theorem eval2_7 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 4) (.lit 11))).eval = n + 44 := by
  simp [Expr.eval]

theorem lem2_8 (x y : Nat) (h : x + 5 ≤ y) : double x + 10 ≤ double y := by
  simp [double]; omega

theorem eval2_9 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 8) (.lit 2))).eval = n + 16 := by
  simp [Expr.eval]

theorem lem2_10 (x y : Nat) (h : x + 5 ≤ y) : double x + 10 ≤ double y := by
  simp [double]; omega

theorem eval2_11 (n : Nat) : (Expr.add (.lit n) (.mul (.lit 3) (.lit 2))).eval = n + 6 := by
  simp [Expr.eval]

end Util
