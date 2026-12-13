import App.Model

namespace App

theorem quad0_0 (x y : Nat) (h : x + 5 ≤ y) : quad x + 20 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct0_1 (a : Account) (h : a.balance = 5) : a.balance + 3 > 0 := by
  omega

theorem list0_2 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 9)).length = xs.length := by
  simp

theorem quad0_3 (x y : Nat) (h : x + 4 ≤ y) : quad x + 16 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct0_4 (a : Account) (h : a.balance = 12) : a.balance + 5 > 0 := by
  omega

theorem list0_5 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 3)).length = xs.length := by
  simp

theorem quad0_6 (x y : Nat) (h : x + 9 ≤ y) : quad x + 36 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct0_7 (a : Account) (h : a.balance = 4) : a.balance + 2 > 0 := by
  omega

theorem list0_8 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 9)).length = xs.length := by
  simp

theorem quad0_9 (x y : Nat) (h : x + 5 ≤ y) : quad x + 20 ≤ quad y := by
  simp [quad_eq]; omega

end App
