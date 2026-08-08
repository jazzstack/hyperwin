#include <stddef.h>
#include <malloc.h>
#include <windows.h>

/* Plain-name MSVC CRT compatibility shims used by the statically-linked
   WebView2 loader. The mangled operator new/delete symbols live in
   src/msvc_shim.rs (LLVM emits them; the mingw assembler/linker cannot). */

unsigned __int64 __security_cookie = 0x2B992DDFA232ULL;
void __security_check_cookie(unsigned __int64 cookie) { (void)cookie; }

/* MSVC Control Flow Guard dispatch. MSVC's x64 convention for
   `__guard_dispatch_icall_fptr` is RAX = call target, RCX = first argument
   (the compiler leaves the arguments in place and puts the target in RAX).
   Non-CFG binary: no validation needed, just jump to the real target. */
__declspec(naked) void __guard_dispatch_icall_stub(void) {
  __asm__ __volatile__("jmp *%rax");
}
void (*__guard_dispatch_icall_fptr)(void) = __guard_dispatch_icall_stub;

/* MSVC thread-safe static-init trio. Guard states:
   0 = not started, 1 = init in progress, -1 = done. */
typedef long _Init_thread_t;
__thread long _Init_thread_epoch = 0;

void _Init_thread_header(_Init_thread_t *thd) {
  for (;;) {
    long v = (long)InterlockedCompareExchange64((volatile LONG64 *)thd, 1, 0);
    if (v == -1) return;
    if (v == 0) { _Init_thread_epoch++; return; }
    while ((long)InterlockedCompareExchange64((volatile LONG64 *)thd, 1, 1) == 1) {
      YieldProcessor();
    }
  }
}
void _Init_thread_footer(_Init_thread_t *thd) {
  InterlockedExchange64((volatile LONG64 *)thd, -1);
  _Init_thread_epoch++;
}
