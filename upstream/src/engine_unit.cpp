// The C engine (src/engine.c, curves.c, syx.c) compiled as C++ for the native build, which builds only top-level .cpp files
// in src/. The same sources still build as C for the 1.x wrapper build (vst/build.sh). mpc_engine() keeps C linkage (engine.h).
#include "engine.c"
#include "curves.c"
#include "syx.c"

// The bank is decoded once at setup. Recall copies one validated dual-layer program.
extern "C" void cc_restore(void* instance,const uint8_t* data,int n){
    p8_t* s=(p8_t*)instance;
    memcpy(s->patch,data,NPATCH);
    patch_clamp(s->patch);
    s->layer_sel=0;s->cur_prog=n%128;
}
