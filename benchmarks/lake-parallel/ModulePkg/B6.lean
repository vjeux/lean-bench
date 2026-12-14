module
public import ModulePkg.A12
public import ModulePkg.A13

public section

@[expose] public def bVal_6 (x : Nat) : Nat := aVal_12 x + aVal_13 x
theorem b_mono_6 (x y : Nat) (h : x ≤ y) : bVal_6 x ≤ bVal_6 y := by
  simp only [bVal_6]
  have h1 := a_bound_12 x y h
  have h2 := a_bound_13 x y h
  omega

end

private theorem b_priv_6_0 (x y : Nat) (h : x + 13 ≤ y) : bVal_6 x + 52 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_1 (x y : Nat) (h : x + 18 ≤ y) : bVal_6 x + 72 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_2 (x y : Nat) (h : x + 23 ≤ y) : bVal_6 x + 92 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_3 (x y : Nat) (h : x + 13 ≤ y) : bVal_6 x + 52 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_4 (x y : Nat) (h : x + 6 ≤ y) : bVal_6 x + 24 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_5 (x y : Nat) (h : x + 14 ≤ y) : bVal_6 x + 56 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_6 (x y : Nat) (h : x + 6 ≤ y) : bVal_6 x + 24 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_7 (x y : Nat) (h : x + 22 ≤ y) : bVal_6 x + 88 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_8 (x y : Nat) (h : x + 6 ≤ y) : bVal_6 x + 24 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_9 (x y : Nat) (h : x + 20 ≤ y) : bVal_6 x + 80 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_10 (x y : Nat) (h : x + 18 ≤ y) : bVal_6 x + 72 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_11 (x y : Nat) (h : x + 14 ≤ y) : bVal_6 x + 56 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_12 (x y : Nat) (h : x + 17 ≤ y) : bVal_6 x + 68 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_13 (x y : Nat) (h : x + 1 ≤ y) : bVal_6 x + 4 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_14 (x y : Nat) (h : x + 20 ≤ y) : bVal_6 x + 80 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_15 (x y : Nat) (h : x + 10 ≤ y) : bVal_6 x + 40 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_16 (x y : Nat) (h : x + 4 ≤ y) : bVal_6 x + 16 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
private theorem b_priv_6_17 (x y : Nat) (h : x + 11 ≤ y) : bVal_6 x + 44 ≤ bVal_6 y := by
  simp only [bVal_6, aVal_12, aVal_13, baseTransform]; omega
