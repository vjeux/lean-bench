namespace Util

def double (n : Nat) : Nat := 2 * n

def clamp (lo hi x : Nat) : Nat := max lo (min hi x)

theorem double_add (a b : Nat) : double (a + b) = double a + double b := by
  simp [double]; omega

theorem clamp_le (lo hi x : Nat) (h : lo ≤ hi) : clamp lo hi x ≤ hi := by
  simp [clamp]; omega

end Util
