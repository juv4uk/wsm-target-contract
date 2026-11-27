; Historical pre-Contract-12 mapping retained only as provenance.
; It is NOT an active semantic registry, compiler dispatch table, or ABI import list.
; SENS Contract 12.0 owns current domain-qualified identities and laws.
((kind . wsm-target-operation-table-archive)
 (schema . "wsm-target-operation-table-archive/1")
 (status . archive-only)
 (active . false)
 (historical-authority . "my-lisp:lib/surface/semantic-registry.lisp")
 (historical-target-contract . ((schema . "wsm-os-target-v1") (version . 6)))
 (operations . 
  (((historical-id . "0002") (historical-target-operation . wsm_atom))
   ((historical-id . "0003") (historical-target-operation . wsm_eq))
   ((historical-id . "0004") (historical-target-operation . wsm_cons))
   ((historical-id . "0005") (historical-target-operation . wsm_car))
   ((historical-id . "0006") (historical-target-operation . wsm_cdr))))
 (active-runtime-imports . ())
 (migration-authority . "juv4uk/sens:contracts/language-contract-12.lisp")
 (retirement-rule . "no historical row grants current callability"))