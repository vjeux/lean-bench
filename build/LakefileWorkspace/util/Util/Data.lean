import Util.Basic

namespace Util

structure Range where
  lo : Nat
  hi : Nat
  deriving Repr, DecidableEq, BEq, Hashable

def Range.width (r : Range) : Nat := r.hi - r.lo

inductive Expr where
  | lit (n : Nat)
  | add (a b : Expr)
  | mul (a b : Expr)
  deriving Repr, DecidableEq

def Expr.eval : Expr → Nat
  | .lit n => n
  | .add a b => a.eval + b.eval
  | .mul a b => a.eval * b.eval

end Util
