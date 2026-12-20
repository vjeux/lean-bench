/-
A Cedar authorization workload: the specification's authorizer (`Cedar.Spec.isAuthorized`, from
cedar-policy/cedar-spec's `cedar-lean`) deciding generated requests against a generated store of
users, groups, folders and documents, and a generated set of policies with scopes and conditions
over attributes, entity hierarchy membership, sets and the request context.
-/
import Cedar.Spec

open Cedar.Spec Cedar.Data

def ty (n : String) : EntityType := { id := n, path := ["Bench"] }
def uid (t : String) (i : Nat) : EntityUID := { ty := ty t, eid := toString i }
def int (n : Nat) : Value := .prim (.int (Int64.ofNat n))
def str (s : String) : Value := .prim (.string s)
def ent (u : EntityUID) : Value := .prim (.entityUID u)

def users := 400
def groups := 40
def folders := 60
def docs := 2000
def depts : Array String := #["eng", "ops", "legal", "sales", "hr"]

def entityList : List (EntityUID × EntityData) :=
  let groupEs := (List.range groups).map fun g =>
    (uid "Group" g, { attrs := Map.make [("name", str s!"group{g}")],
                      ancestors := if g ≥ 8 then Set.make [uid "Group" (g % 8)] else Set.empty,
                      tags := Map.empty })
  let userEs := (List.range users).map fun u =>
    (uid "User" u, { attrs := Map.make [("level", int (u % 7)), ("dept", str depts[u % 5]!),
                                        ("projects", .set (Set.make [int (u % 11), int (u % 13)]))],
                     ancestors := Set.make [uid "Group" (u % groups), uid "Group" ((u * 7) % groups)],
                     tags := Map.empty })
  let folderEs := (List.range folders).map fun f =>
    (uid "Folder" f, { attrs := Map.make [("dept", str depts[f % 5]!)],
                       ancestors := if f ≥ 6 then Set.make [uid "Folder" (f % 6)] else Set.empty,
                       tags := Map.empty })
  let docEs := (List.range docs).map fun d =>
    (uid "Document" d, { attrs := Map.make [("owner", ent (uid "User" ((d * 31) % users))),
                                            ("classification", int (d % 6)),
                                            ("project", int (d % 11)),
                                            ("dept", str depts[d % 5]!)],
                         ancestors := Set.make [uid "Folder" (d % folders)],
                         tags := Map.empty })
  let actionEs := (List.range 4).map fun a =>
    (uid "Action" a, { attrs := Map.empty, ancestors := Set.empty, tags := Map.empty })
  groupEs ++ userEs ++ folderEs ++ docEs ++ actionEs

def attr (v : Var) (a : Attr) : Expr := .getAttr (.var v) a

def policyList : List Policy :=
  let reads := (List.range 120).map fun i =>
    { id := s!"read{i}", effect := .permit,
      principalScope := .principalScope (.mem (uid "Group" (i % groups))),
      actionScope := .actionScope (.eq (uid "Action" 0)),
      resourceScope := .resourceScope (.mem (uid "Folder" (i % folders))),
      condition := [{ kind := .when,
                      body := .binaryApp .lessEq (attr .resource "classification") (attr .principal "level") }] }
  let projects := (List.range 40).map fun i =>
    { id := s!"project{i}", effect := .permit,
      principalScope := .principalScope .any,
      actionScope := .actionInAny [uid "Action" 0, uid "Action" 1],
      resourceScope := .resourceScope (.isMem (ty "Document") (uid "Folder" (i % 6))),
      condition := [{ kind := .when,
                      body := .and (.binaryApp .contains (attr .principal "projects") (attr .resource "project"))
                                   (.binaryApp .eq (attr .principal "dept") (attr .resource "dept")) }] }
  let owners :=
    [{ id := "owner", effect := .permit,
       principalScope := .principalScope .any, actionScope := .actionScope .any,
       resourceScope := .resourceScope (.is (ty "Document")),
       condition := [{ kind := .when, body := .binaryApp .eq (attr .resource "owner") (.var .principal) }] },
     { id := "no-delete-after-hours", effect := .forbid,
       principalScope := .principalScope .any, actionScope := .actionScope (.eq (uid "Action" 2)),
       resourceScope := .resourceScope .any,
       condition := [{ kind := .unless,
                       body := .binaryApp .less (attr .context "hour") (.lit (.int (Int64.ofNat 18))) }] },
     { id := "legal-hold", effect := .forbid,
       principalScope := .principalScope .any, actionScope := .actionInAny [uid "Action" 2, uid "Action" 3],
       resourceScope := .resourceScope (.mem (uid "Folder" 5)),
       condition := [{ kind := .unless,
                       body := .binaryApp .eq (attr .principal "dept") (.lit (.string "legal")) }] }]
  reads ++ projects ++ owners

def main (args : List String) : IO Unit := do
  let n := (args.head? >>= String.toNat?).getD 20000
  let es : Entities := Map.make entityList
  let ps := policyList
  let mut allow := 0
  let mut deny := 0
  let mut errors := 0
  let mut determining := 0
  for i in [0:n] do
    let req : Request :=
      { principal := uid "User" ((i * 17) % users), action := uid "Action" (i % 4),
        resource := uid "Document" ((i * 7919) % docs),
        context := Map.make [("hour", int (i % 24))] }
    let r := isAuthorized req es ps
    match r.decision with
    | .allow => allow := allow + 1
    | .deny => deny := deny + 1
    errors := errors + r.erroringPolicies.size
    determining := determining + r.determiningPolicies.size
  IO.println s!"requests {n}: allow {allow}, deny {deny}, determining policies {determining}, erroring policies {errors}"
