module
public import ModulePkg.A10
public import ModulePkg.A11

public section

@[expose] public def bVal_5 (x : Nat) : Nat := aVal_10 x + aVal_11 x
theorem b_mono_5 (x y : Nat) (h : x ≤ y) : bVal_5 x ≤ bVal_5 y := by
  simp only [bVal_5]
  have h1 := a_bound_10 x y h
  have h2 := a_bound_11 x y h
  omega

end

private theorem b_priv_5_0 (x y : Nat) (h : x + 13 ≤ y) : bVal_5 x + 52 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_1 (x y : Nat) (h : x + 8 ≤ y) : bVal_5 x + 32 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_2 (x y : Nat) (h : x + 5 ≤ y) : bVal_5 x + 20 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_3 (x y : Nat) (h : x + 18 ≤ y) : bVal_5 x + 72 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_4 (x y : Nat) (h : x + 16 ≤ y) : bVal_5 x + 64 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_5 (x y : Nat) (h : x + 10 ≤ y) : bVal_5 x + 40 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_6 (x y : Nat) (h : x + 20 ≤ y) : bVal_5 x + 80 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_7 (x y : Nat) (h : x + 14 ≤ y) : bVal_5 x + 56 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_8 (x y : Nat) (h : x + 20 ≤ y) : bVal_5 x + 80 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_9 (x y : Nat) (h : x + 23 ≤ y) : bVal_5 x + 92 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_10 (x y : Nat) (h : x + 3 ≤ y) : bVal_5 x + 12 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_11 (x y : Nat) (h : x + 4 ≤ y) : bVal_5 x + 16 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_12 (x y : Nat) (h : x + 18 ≤ y) : bVal_5 x + 72 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_13 (x y : Nat) (h : x + 4 ≤ y) : bVal_5 x + 16 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_14 (x y : Nat) (h : x + 19 ≤ y) : bVal_5 x + 76 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_15 (x y : Nat) (h : x + 21 ≤ y) : bVal_5 x + 84 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_16 (x y : Nat) (h : x + 2 ≤ y) : bVal_5 x + 8 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
private theorem b_priv_5_17 (x y : Nat) (h : x + 11 ≤ y) : bVal_5 x + 44 ≤ bVal_5 y := by
  simp only [bVal_5, aVal_10, aVal_11, baseTransform]; omega
