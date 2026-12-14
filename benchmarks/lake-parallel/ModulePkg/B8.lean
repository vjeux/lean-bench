module
public import ModulePkg.A16
public import ModulePkg.A17

public section

@[expose] public def bVal_8 (x : Nat) : Nat := aVal_16 x + aVal_17 x
theorem b_mono_8 (x y : Nat) (h : x ≤ y) : bVal_8 x ≤ bVal_8 y := by
  simp only [bVal_8]
  have h1 := a_bound_16 x y h
  have h2 := a_bound_17 x y h
  omega

end

private theorem b_priv_8_0 (x y : Nat) (h : x + 21 ≤ y) : bVal_8 x + 84 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_1 (x y : Nat) (h : x + 18 ≤ y) : bVal_8 x + 72 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_2 (x y : Nat) (h : x + 14 ≤ y) : bVal_8 x + 56 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_3 (x y : Nat) (h : x + 7 ≤ y) : bVal_8 x + 28 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_4 (x y : Nat) (h : x + 1 ≤ y) : bVal_8 x + 4 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_5 (x y : Nat) (h : x + 5 ≤ y) : bVal_8 x + 20 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_6 (x y : Nat) (h : x + 9 ≤ y) : bVal_8 x + 36 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_7 (x y : Nat) (h : x + 16 ≤ y) : bVal_8 x + 64 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_8 (x y : Nat) (h : x + 9 ≤ y) : bVal_8 x + 36 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_9 (x y : Nat) (h : x + 22 ≤ y) : bVal_8 x + 88 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_10 (x y : Nat) (h : x + 21 ≤ y) : bVal_8 x + 84 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_11 (x y : Nat) (h : x + 20 ≤ y) : bVal_8 x + 80 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_12 (x y : Nat) (h : x + 1 ≤ y) : bVal_8 x + 4 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_13 (x y : Nat) (h : x + 16 ≤ y) : bVal_8 x + 64 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_14 (x y : Nat) (h : x + 8 ≤ y) : bVal_8 x + 32 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_15 (x y : Nat) (h : x + 14 ≤ y) : bVal_8 x + 56 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_16 (x y : Nat) (h : x + 21 ≤ y) : bVal_8 x + 84 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
private theorem b_priv_8_17 (x y : Nat) (h : x + 10 ≤ y) : bVal_8 x + 40 ≤ bVal_8 y := by
  simp only [bVal_8, aVal_16, aVal_17, baseTransform]; omega
