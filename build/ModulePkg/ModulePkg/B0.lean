module
public import ModulePkg.A0
public import ModulePkg.A1

public section

@[expose] public def bVal_0 (x : Nat) : Nat := aVal_0 x + aVal_1 x
theorem b_mono_0 (x y : Nat) (h : x ≤ y) : bVal_0 x ≤ bVal_0 y := by
  simp only [bVal_0]
  have h1 := a_bound_0 x y h
  have h2 := a_bound_1 x y h
  omega

end

private theorem b_priv_0_0 (x y : Nat) (h : x + 18 ≤ y) : bVal_0 x + 72 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_1 (x y : Nat) (h : x + 20 ≤ y) : bVal_0 x + 80 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_2 (x y : Nat) (h : x + 2 ≤ y) : bVal_0 x + 8 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_3 (x y : Nat) (h : x + 19 ≤ y) : bVal_0 x + 76 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_4 (x y : Nat) (h : x + 13 ≤ y) : bVal_0 x + 52 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_5 (x y : Nat) (h : x + 12 ≤ y) : bVal_0 x + 48 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_6 (x y : Nat) (h : x + 20 ≤ y) : bVal_0 x + 80 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_7 (x y : Nat) (h : x + 1 ≤ y) : bVal_0 x + 4 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_8 (x y : Nat) (h : x + 21 ≤ y) : bVal_0 x + 84 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_9 (x y : Nat) (h : x + 8 ≤ y) : bVal_0 x + 32 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_10 (x y : Nat) (h : x + 17 ≤ y) : bVal_0 x + 68 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_11 (x y : Nat) (h : x + 5 ≤ y) : bVal_0 x + 20 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_12 (x y : Nat) (h : x + 19 ≤ y) : bVal_0 x + 76 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_13 (x y : Nat) (h : x + 19 ≤ y) : bVal_0 x + 76 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_14 (x y : Nat) (h : x + 14 ≤ y) : bVal_0 x + 56 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_15 (x y : Nat) (h : x + 8 ≤ y) : bVal_0 x + 32 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_16 (x y : Nat) (h : x + 20 ≤ y) : bVal_0 x + 80 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
private theorem b_priv_0_17 (x y : Nat) (h : x + 16 ≤ y) : bVal_0 x + 64 ≤ bVal_0 y := by
  simp only [bVal_0, aVal_0, aVal_1, baseTransform]; omega
