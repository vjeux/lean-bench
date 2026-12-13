import App.Model

namespace App

theorem quad6_0 (x y : Nat) (h : x + 6 ≤ y) : quad x + 24 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct6_1 (a : Account) (h : a.balance = 11) : a.balance + 3 > 0 := by
  omega

theorem list6_2 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 8)).length = xs.length := by
  simp

theorem quad6_3 (x y : Nat) (h : x + 7 ≤ y) : quad x + 28 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct6_4 (a : Account) (h : a.balance = 11) : a.balance + 5 > 0 := by
  omega

theorem list6_5 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 2)).length = xs.length := by
  simp

theorem quad6_6 (x y : Nat) (h : x + 6 ≤ y) : quad x + 24 ≤ quad y := by
  simp [quad_eq]; omega

theorem acct6_7 (a : Account) (h : a.balance = 9) : a.balance + 6 > 0 := by
  omega

theorem list6_8 (xs : List Nat) : (xs.map quad).length = xs.length ∧ (xs.map (· + 3)).length = xs.length := by
  simp

theorem quad6_9 (x y : Nat) (h : x + 5 ≤ y) : quad x + 20 ≤ quad y := by
  simp [quad_eq]; omega

end App
