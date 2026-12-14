module
public import ModulePkg.B2
public import ModulePkg.B3

public section

@[expose] public def cVal_1 (x : Nat) : Nat := bVal_2 x + bVal_3 x
theorem c_mono_1 (x y : Nat) (h : x ≤ y) : cVal_1 x ≤ cVal_1 y := by
  simp only [cVal_1]
  have h1 := b_mono_2 x y h
  have h2 := b_mono_3 x y h
  omega

end

private theorem c_priv_1_0 (x y : Nat) (h : x + 10 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_1 (x y : Nat) (h : x + 8 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_2 (x y : Nat) (h : x + 10 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_3 (x y : Nat) (h : x + 7 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_4 (x y : Nat) (h : x + 12 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_5 (x y : Nat) (h : x + 17 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_6 (x y : Nat) (h : x + 13 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_7 (x y : Nat) (h : x + 4 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_8 (x y : Nat) (h : x + 15 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_9 (x y : Nat) (h : x + 19 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_10 (x y : Nat) (h : x + 12 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_11 (x y : Nat) (h : x + 6 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_12 (x y : Nat) (h : x + 13 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_13 (x y : Nat) (h : x + 16 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
private theorem c_priv_1_14 (x y : Nat) (h : x + 12 ≤ y) : cVal_1 x ≤ cVal_1 y := by
  exact c_mono_1 x y (by omega)
