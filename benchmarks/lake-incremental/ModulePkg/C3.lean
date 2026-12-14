module
public import ModulePkg.B6
public import ModulePkg.B7

public section

@[expose] public def cVal_3 (x : Nat) : Nat := bVal_6 x + bVal_7 x
theorem c_mono_3 (x y : Nat) (h : x ≤ y) : cVal_3 x ≤ cVal_3 y := by
  simp only [cVal_3]
  have h1 := b_mono_6 x y h
  have h2 := b_mono_7 x y h
  omega

end

private theorem c_priv_3_0 (x y : Nat) (h : x + 2 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_1 (x y : Nat) (h : x + 7 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_2 (x y : Nat) (h : x + 17 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_3 (x y : Nat) (h : x + 18 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_4 (x y : Nat) (h : x + 18 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_5 (x y : Nat) (h : x + 16 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_6 (x y : Nat) (h : x + 1 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_7 (x y : Nat) (h : x + 19 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_8 (x y : Nat) (h : x + 4 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_9 (x y : Nat) (h : x + 12 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_10 (x y : Nat) (h : x + 5 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_11 (x y : Nat) (h : x + 14 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_12 (x y : Nat) (h : x + 5 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_13 (x y : Nat) (h : x + 5 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
private theorem c_priv_3_14 (x y : Nat) (h : x + 4 ≤ y) : cVal_3 x ≤ cVal_3 y := by
  exact c_mono_3 x y (by omega)
