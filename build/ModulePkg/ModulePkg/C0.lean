module
public import ModulePkg.B0
public import ModulePkg.B1

public section

@[expose] public def cVal_0 (x : Nat) : Nat := bVal_0 x + bVal_1 x
theorem c_mono_0 (x y : Nat) (h : x ≤ y) : cVal_0 x ≤ cVal_0 y := by
  simp only [cVal_0]
  have h1 := b_mono_0 x y h
  have h2 := b_mono_1 x y h
  omega

end

private theorem c_priv_0_0 (x y : Nat) (h : x + 12 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_1 (x y : Nat) (h : x + 18 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_2 (x y : Nat) (h : x + 16 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_3 (x y : Nat) (h : x + 15 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_4 (x y : Nat) (h : x + 10 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_5 (x y : Nat) (h : x + 7 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_6 (x y : Nat) (h : x + 6 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_7 (x y : Nat) (h : x + 2 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_8 (x y : Nat) (h : x + 2 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_9 (x y : Nat) (h : x + 6 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_10 (x y : Nat) (h : x + 10 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_11 (x y : Nat) (h : x + 14 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_12 (x y : Nat) (h : x + 3 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_13 (x y : Nat) (h : x + 9 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
private theorem c_priv_0_14 (x y : Nat) (h : x + 15 ≤ y) : cVal_0 x ≤ cVal_0 y := by
  exact c_mono_0 x y (by omega)
