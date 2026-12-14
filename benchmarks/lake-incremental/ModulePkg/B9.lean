module
public import ModulePkg.A18
public import ModulePkg.A19

public section

@[expose] public def bVal_9 (x : Nat) : Nat := aVal_18 x + aVal_19 x
theorem b_mono_9 (x y : Nat) (h : x ≤ y) : bVal_9 x ≤ bVal_9 y := by
  simp only [bVal_9]
  have h1 := a_bound_18 x y h
  have h2 := a_bound_19 x y h
  omega

end

private theorem b_priv_9_0 (x y : Nat) (h : x + 14 ≤ y) : bVal_9 x + 56 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_1 (x y : Nat) (h : x + 21 ≤ y) : bVal_9 x + 84 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_2 (x y : Nat) (h : x + 19 ≤ y) : bVal_9 x + 76 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_3 (x y : Nat) (h : x + 16 ≤ y) : bVal_9 x + 64 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_4 (x y : Nat) (h : x + 22 ≤ y) : bVal_9 x + 88 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_5 (x y : Nat) (h : x + 8 ≤ y) : bVal_9 x + 32 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_6 (x y : Nat) (h : x + 17 ≤ y) : bVal_9 x + 68 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_7 (x y : Nat) (h : x + 4 ≤ y) : bVal_9 x + 16 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_8 (x y : Nat) (h : x + 9 ≤ y) : bVal_9 x + 36 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_9 (x y : Nat) (h : x + 22 ≤ y) : bVal_9 x + 88 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_10 (x y : Nat) (h : x + 15 ≤ y) : bVal_9 x + 60 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_11 (x y : Nat) (h : x + 11 ≤ y) : bVal_9 x + 44 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_12 (x y : Nat) (h : x + 12 ≤ y) : bVal_9 x + 48 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_13 (x y : Nat) (h : x + 7 ≤ y) : bVal_9 x + 28 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_14 (x y : Nat) (h : x + 12 ≤ y) : bVal_9 x + 48 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_15 (x y : Nat) (h : x + 22 ≤ y) : bVal_9 x + 88 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_16 (x y : Nat) (h : x + 7 ≤ y) : bVal_9 x + 28 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
private theorem b_priv_9_17 (x y : Nat) (h : x + 23 ≤ y) : bVal_9 x + 92 ≤ bVal_9 y := by
  simp only [bVal_9, aVal_18, aVal_19, baseTransform]; omega
