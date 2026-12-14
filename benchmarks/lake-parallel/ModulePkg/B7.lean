module
public import ModulePkg.A14
public import ModulePkg.A15

public section

@[expose] public def bVal_7 (x : Nat) : Nat := aVal_14 x + aVal_15 x
theorem b_mono_7 (x y : Nat) (h : x ≤ y) : bVal_7 x ≤ bVal_7 y := by
  simp only [bVal_7]
  have h1 := a_bound_14 x y h
  have h2 := a_bound_15 x y h
  omega

end

private theorem b_priv_7_0 (x y : Nat) (h : x + 9 ≤ y) : bVal_7 x + 36 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_1 (x y : Nat) (h : x + 5 ≤ y) : bVal_7 x + 20 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_2 (x y : Nat) (h : x + 12 ≤ y) : bVal_7 x + 48 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_3 (x y : Nat) (h : x + 8 ≤ y) : bVal_7 x + 32 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_4 (x y : Nat) (h : x + 16 ≤ y) : bVal_7 x + 64 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_5 (x y : Nat) (h : x + 8 ≤ y) : bVal_7 x + 32 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_6 (x y : Nat) (h : x + 11 ≤ y) : bVal_7 x + 44 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_7 (x y : Nat) (h : x + 4 ≤ y) : bVal_7 x + 16 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_8 (x y : Nat) (h : x + 23 ≤ y) : bVal_7 x + 92 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_9 (x y : Nat) (h : x + 5 ≤ y) : bVal_7 x + 20 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_10 (x y : Nat) (h : x + 16 ≤ y) : bVal_7 x + 64 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_11 (x y : Nat) (h : x + 5 ≤ y) : bVal_7 x + 20 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_12 (x y : Nat) (h : x + 17 ≤ y) : bVal_7 x + 68 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_13 (x y : Nat) (h : x + 14 ≤ y) : bVal_7 x + 56 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_14 (x y : Nat) (h : x + 21 ≤ y) : bVal_7 x + 84 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_15 (x y : Nat) (h : x + 14 ≤ y) : bVal_7 x + 56 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_16 (x y : Nat) (h : x + 8 ≤ y) : bVal_7 x + 32 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
private theorem b_priv_7_17 (x y : Nat) (h : x + 23 ≤ y) : bVal_7 x + 92 ≤ bVal_7 y := by
  simp only [bVal_7, aVal_14, aVal_15, baseTransform]; omega
