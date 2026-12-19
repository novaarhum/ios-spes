/*
 * Drive libredwood-gl's CoreAnimation function awareness from inside backboardd.
 *
 * The staged HackiOS EAGL bridge replaces the EAGLContext methods and defines
 * redwood_gl_function_values()/_refused(), but CoreAnimation only calls those
 * through two virtual methods of CA::OGL::GLESContext. Without this small hook
 * every draw looks like function 90 and has no numbers, so the bridge's vibrant
 * colour-matrix (function 45), masking (function 20) and group paths never run.
 *
 * Adapted from ios-topaz userland/gpu/topaz_inject.c, which targets the same
 * iPhone X iOS 16.7.16 (20H392) dyld shared cache. Each vtable slot is checked
 * against its expected original function before it is touched; a mismatch only
 * logs and leaves the slot alone. Installed by the guarded EAGL constructor
 * after spes_gl_preflight() succeeds, so software boots are untouched.
 */
#include <dlfcn.h>
#include <mach/mach.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/sysctl.h>
#include <sys/ucontext.h>
#include <unistd.h>

extern const void *_dyld_get_shared_cache_range(size_t *length);
extern void redwood_gl_function_refused(unsigned function);
extern void redwood_gl_function_values(void *context, unsigned function, unsigned index, size_t components,
    size_t count, const float *values);

#define CACHE_BASE              0x180000000UL
#define VT_GLES_CONTEXT         0x1d5b2f6e8UL   /* vtable for CA::OGL::GLESContext */
#define VSLOT(vtable, offset)   ((vtable) + 0x10 + (offset))
#define FN_FUNCTION_SUPPORTED   0x1884b2164UL   /* CA::OGL::GLContext::function_supported() const */
#define FN_FUNCTION_UNIFORM     0x1884b21acUL   /* CA::OGL::GLContext::function_uniform(unsigned, unsigned long, unsigned long, float const*) */

static uintptr_t slide;

static void *
replace_virtual(const char *what, uintptr_t slot, uintptr_t expected, void *replacement)
{
	uintptr_t *entry = (uintptr_t *)(slot + slide);
	vm_address_t page = (vm_address_t)entry & ~(vm_address_t)(vm_page_size - 1);
	void *original;

	if (*entry != expected + slide) {
		fprintf(stderr, "redwood-gl: GLESContext %s: slot holds %#lx, expected %#lx: left alone\n", what,
		    *entry - slide, expected);
		return NULL;
	}
	if (vm_protect(mach_task_self(), page, vm_page_size, FALSE,
	    VM_PROT_READ | VM_PROT_WRITE | VM_PROT_COPY) != KERN_SUCCESS) {
		fprintf(stderr, "redwood-gl: GLESContext %s: table not writable: left alone\n", what);
		return NULL;
	}
	original = (void *)*entry;
	*entry = (uintptr_t)replacement;
	vm_protect(mach_task_self(), page, vm_page_size, FALSE, VM_PROT_READ);
	return original;
}

static int (*orig_function_supported)(void *context);
static void (*orig_function_uniform)(void *context, unsigned index, size_t components, size_t count,
    const float *values);

static unsigned
context_function(void *context)
{
	return *(*(uint8_t **)((char *)context + 0x10) + 0x10);
}

static int
my_function_supported(void *context)
{
	static uint8_t said[256];
	int supported = orig_function_supported(context);
	unsigned function = context_function(context);

	if (!supported) {
		redwood_gl_function_refused(function);
		if (!said[function & 255]) {
			said[function & 255] = 1;
			fprintf(stderr, "redwood-gl: CoreAnimation's GL renderer has no function %u\n", function);
		}
	}
	return supported;
}

static void
my_function_uniform(void *context, unsigned index, size_t components, size_t count, const float *values)
{
	redwood_gl_function_values(context, context_function(context), index, components, count, values);
	orig_function_uniform(context, index, components, count, values);
}

/* Where a crash happened, printed to stderr (the kernel log): image + offset + symbol. */
static void
redwood_where(const char *what, void *addr)
{
	Dl_info info;

	if (dladdr(addr, &info) && info.dli_fname != NULL) {
		fprintf(stderr, "redwood-crash: %s %p = %s+0x%lx (%s)\n", what, addr, info.dli_fname,
		    (unsigned long)((char *)addr - (char *)info.dli_fbase), info.dli_sname ? info.dli_sname : "?");
	} else {
		fprintf(stderr, "redwood-crash: %s %p (no image)\n", what, addr);
	}
}

static void
redwood_crash(int sig, siginfo_t *si, void *uc_)
{
	ucontext_t *uc = (ucontext_t *)uc_;

	fprintf(stderr, "redwood-crash: signal %d at address %p\n", sig, si ? si->si_addr : NULL);
	if (uc != NULL && uc->uc_mcontext != NULL) {
		redwood_where("pc", (void *)uc->uc_mcontext->__ss.__pc);
		redwood_where("lr", (void *)uc->uc_mcontext->__ss.__lr);
	}
	signal(sig, SIG_DFL);
	raise(sig);
}

static void
redwood_crash_handlers(void)
{
	struct sigaction sa;
	int sigs[] = { SIGSEGV, SIGBUS, SIGABRT, SIGILL, SIGTRAP, SIGFPE };

	memset(&sa, 0, sizeof(sa));
	sa.sa_sigaction = redwood_crash;
	sa.sa_flags = SA_SIGINFO;
	for (unsigned i = 0; i < sizeof(sigs) / sizeof(sigs[0]); i++) {
		sigaction(sigs[i], &sa, NULL);
	}
}

void
spes_gl_hooks_install(void)
{
	const char *name = getprogname();
	size_t length = 0;
	const void *cache;

	if (name == NULL || strcmp(name, "backboardd") != 0) {
		return;
	}
	cache = _dyld_get_shared_cache_range(&length);
	if (cache == NULL) {
		fprintf(stderr, "redwood-gl: GLESContext hooks: no shared cache range: left alone\n");
		return;
	}
	slide = (uintptr_t)cache - CACHE_BASE;
	redwood_crash_handlers();
	orig_function_supported = replace_virtual("function_supported", VSLOT(VT_GLES_CONTEXT, 0x378),
	    FN_FUNCTION_SUPPORTED, my_function_supported);
	if (orig_function_supported != NULL) {
		orig_function_uniform = replace_virtual("function_uniform", VSLOT(VT_GLES_CONTEXT, 0x388),
		    FN_FUNCTION_UNIFORM, my_function_uniform);
	}
	fprintf(stderr, "redwood-gl: GLESContext hooks: function_supported %s, function_uniform %s\n",
	    orig_function_supported ? "on" : "OFF", orig_function_uniform ? "on" : "OFF");
}
