import Lean

/-!
# Deriving handlers

Stresses the `deriving` handlers on large types: `DecidableEq`, `BEq`, `Repr`, `Hashable`,
`Ord`, `Inhabited` and Lean's `ToJson`/`FromJson` on a 300-constructor enumeration, on
inductive types with many constructors that carry fields and on a structure with many fields
(all generated, after `tests/elab_bench/big_deceq.lean` and `big_beq.lean` in the Lean 4
repository; Copyright (c) the Lean FRO and Lean 4 contributors, Apache License 2.0), and `BEq`,
`Repr`, `Hashable` and `Inhabited` on a nested and on a mutual inductive. Each derived instance
is generated as syntax, elaborated and compiled.
-/

set_option Elab.async false
set_option maxHeartbeats 0
set_option maxRecDepth 10000

namespace Deriving.Generated

open Lean Elab Command Parser.Command Parser.Term

/--
`#enum_gen T n` creates an enumeration `T` with `n` constructors deriving the usual classes.
-/
syntax (name := enumGen) "#enum_gen " ident num : command

@[command_elab enumGen]
def enumGenImpl : CommandElab := fun stx => do
  match stx with
  | `(#enum_gen $t $n) =>
    let cons ← Array.ofFnM (n := n.getNat) fun i =>
      `(ctor| | $(mkIdent (Name.mkSimple s!"c{i}")):ident)
    elabCommand (← `(inductive $t:ident where
        $cons:ctor*
        deriving DecidableEq, BEq, Repr, Hashable, Ord, Inhabited, ToJson, FromJson))
  | _ => throwUnsupportedSyntax

/--
`#data_gen T n` creates an inductive type `T` with `n` constructors carrying zero to three
fields of types `Nat`, `String`, `Bool`, `List Nat` and `T`, deriving the usual classes.
-/
syntax (name := dataGen) "#data_gen " ident num : command

@[command_elab dataGen]
def dataGenImpl : CommandElab := fun stx => do
  match stx with
  | `(#data_gen $t $n) =>
    let tys : Array Term := #[← `(Nat), ← `(String), ← `($t:ident), ← `(Bool), ← `(List Nat)]
    let cons ← Array.ofFnM (n := n.getNat) fun i => do
      let arity := i.val % 4
      let fields ← Array.ofFnM (n := arity) fun j => do
        let x := mkIdent (Name.mkSimple s!"x{j}")
        `(bracketedBinderF| ($x : $(tys[(i.val + j.val) % tys.size]!)))
      `(ctor| | $(mkIdent (Name.mkSimple s!"k{i}")):ident $fields*)
    elabCommand (← `(inductive $t:ident where
        $cons:ctor*
        deriving DecidableEq, BEq, Repr, Hashable, Ord, Inhabited, ToJson, FromJson))
  | _ => throwUnsupportedSyntax

/--
`#struct_gen S n` creates a structure `S` with `n` fields deriving the usual classes.
-/
syntax (name := structGen) "#struct_gen " ident num : command

@[command_elab structGen]
def structGenImpl : CommandElab := fun stx => do
  match stx with
  | `(#struct_gen $s $n) =>
    let tys : Array Term := #[← `(Nat), ← `(String), ← `(Bool), ← `(List Nat), ← `(Option Int)]
    let fields ← Array.ofFnM (n := n.getNat) fun i => do
      `(structSimpleBinder| $(mkIdent (Name.mkSimple s!"f{i}")):ident : $(tys[i.val % tys.size]!))
    elabCommand (← `(structure $s:ident where
        $fields:structSimpleBinder*
        deriving DecidableEq, BEq, Repr, Hashable, Ord, Inhabited, ToJson, FromJson))
  | _ => throwUnsupportedSyntax

#enum_gen Opcode 300
#data_gen Instr 120
#data_gen Token 80
#struct_gen Config 80

end Deriving.Generated

namespace Deriving

/-- A nested inductive: children in a `List` and an `Option`. -/
inductive Json' where
  | null
  | bool (b : Bool)
  | num (n : Int)
  | str (s : String)
  | arr (xs : List Json')
  | obj (kvs : List (String × Json'))
  | opt (o : Option Json')
  deriving BEq, Repr, Hashable, Inhabited

mutual
  inductive Stmt where
    | skip
    | assign (x : String) (e : Term)
    | seq (a b : Stmt)
    | ite (c : Term) (t e : Stmt)
    | while (c : Term) (body : Stmt)
    | block (ss : List Stmt)
    deriving BEq, Repr, Hashable, Inhabited
  inductive Term where
    | lit (n : Nat)
    | var (x : String)
    | bin (op : String) (a b : Term)
    | call (f : String) (args : List Term)
    | lam (x : String) (body : Stmt)
    deriving BEq, Repr, Hashable, Inhabited
end

open Generated in
example : Opcode.c17 ≠ Opcode.c42 := by decide

open Generated in
example : Instr.k7 .k0 true [1, 2] ≠ .k7 .k4 true [1, 2] := by decide

end Deriving
