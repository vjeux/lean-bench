module
public import ModulePkg.C0
public import ModulePkg.C1
public import ModulePkg.C2
public import ModulePkg.C3
public import ModulePkg.C4
public import ModulePkg.C5

public section

def pkgRoot (x : Nat) : Nat :=
  cVal_0 x + cVal_1 x + cVal_2 x + cVal_3 x + cVal_4 x + cVal_5 x

theorem pkgRoot_mono (x y : Nat) (h : x ≤ y) : pkgRoot x ≤ pkgRoot y := by
  simp only [pkgRoot]
  have h0 := c_mono_0 x y h
  have h1 := c_mono_1 x y h
  have h2 := c_mono_2 x y h
  have h3 := c_mono_3 x y h
  have h4 := c_mono_4 x y h
  have h5 := c_mono_5 x y h
  omega

end
