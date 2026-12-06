;; Command errors (native fixture, T058): calls run_command four ways and
;; logs each answer: an unknown command, a workload name in place of its id,
;; a missing parameter, and a command that runs.
;; Build: the test `job_modules_match_their_sources` writes job.wasm.
(module
  (import "infrawerf" "call" (func $call (param i32 i32) (result i64)))
  (import "infrawerf" "log" (func $log (param i32 i32)))
  (import "infrawerf" "result" (func $result (param i32 i32)))
  (memory (export "memory") 2)
  (global $heap (mut i32) (i32.const 16384))
  (func (export "alloc") (param $len i32) (result i32)
    (local $p i32)
    (local.set $p (global.get $heap))
    (global.set $heap (i32.add (global.get $heap) (local.get $len)))
    (local.get $p))
  (func $ptr (param $a i64) (result i32) (i32.wrap_i64 (i64.shr_u (local.get $a) (i64.const 32))))
  (func $len (param $a i64) (result i32) (i32.wrap_i64 (local.get $a)))
  (data (i32.const 0) "{\22function\22:\22run_command\22,\22args\22:{\22contribution_id\22:\22no-such-command\22}}")
  (data (i32.const 512) "{\22function\22:\22run_command\22,\22args\22:{\22contribution_id\22:\22unit-name\22,\22parameters\22:{\22unit\22:\22fixture-worker.service\22}}}")
  (data (i32.const 1024) "{\22function\22:\22run_command\22,\22args\22:{\22contribution_id\22:\22unit-name\22}}")
  (data (i32.const 1536) "{\22function\22:\22run_command\22,\22args\22:{\22contribution_id\22:\22node-name\22}}")
  (func $say (param $a i64)
    (call $log (call $ptr (local.get $a)) (call $len (local.get $a))))
  (func (export "run") (result i32)
    (call $say (call $call (i32.const 0) (i32.const 71)))
    (call $say (call $call (i32.const 512) (i32.const 112)))
    (call $say (call $call (i32.const 1024) (i32.const 65)))
    (call $say (call $call (i32.const 1536) (i32.const 65)))
    (i32.const 0)))
