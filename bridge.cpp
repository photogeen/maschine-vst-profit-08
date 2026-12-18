#include <cstdio>
#include <cmath>
#include <algorithm>
#include <string>
#include <cstring>
#include <dlfcn.h>
#include "controls.h"
static std::string resources(){
 Dl_info info{};
 if(!dladdr((void*)&resources,&info))return "";
 std::string path(info.dli_fname);return path.substr(0,path.rfind('/'))+"/../Resources";
}
extern "C" void cc_restore(void*,const uint8_t*,int);
#include "engine.h"
#include "patch_tab.h"
struct Library {
 uint8_t states[256][384]{};
 char labels[256][17]{};
 int size=8;
 Library(){
  auto f=fopen((resources()+"/factory.dat").c_str(),"rb");
  if(f){
   if(fread(states,384,256,f)==256 && fgetc(f)==EOF)size=128;
   fclose(f);
  }
  // Two small original CreativeCave banks when no personal dump is installed.
  static const struct Tone {const char* title; int shape,interval,filter,reso,env,decay,attack,sustain,release;} tones[]={
   {"Copper Brass",1,0,86,20,180,48,14,100,38},{"Short Circuit",3,12,48,61,209,46,0,12,14},
   {"River Keys",2,12,90,11,166,63,2,68,61},{"Twin Pines",24,7,98,19,152,55,26,111,76},
   {"Dry Pulse",64,0,69,34,170,28,1,71,20},{"Cloud Atlas",2,7,80,22,182,83,60,98,92},
   {"Octave Hook",1,12,109,38,151,35,3,118,32},{"Tin Roof",3,19,100,65,191,40,0,8,47},
   {"Deep Pocket",1,0,40,23,208,37,0,91,16},{"Chalk Bass",53,12,54,30,192,42,1,90,22},
   {"Subway",3,0,60,40,150,29,5,121,13},{"Rubber Step",2,7,47,85,221,36,0,61,12},
   {"Hard Sync",1,12,90,37,173,63,1,95,20},{"Night Drive",42,0,81,46,186,55,7,69,49},
   {"Glass Pluck",3,19,99,36,198,66,0,5,55},{"Warm Fade",2,0,83,11,163,86,43,105,78}
  };
  for(int n=0;n<2*size;n++){
   auto p=states[n];
   if(size==8){
    for(int k=0;k<NPATCH;k++)p[k]=PTAB[k].def;
    const auto& t=tones[n];
    auto set=[&](const char* key,int value){for(int k=0;k<NPATCH;k++)if(!strcmp(PTAB[k].key,key))p[k]=value;};
    set("osc1_shape",t.shape);set("osc2_shape",n%3+1);
    set("osc1_freq",n>=8&&n<12?12:24);set("osc2_freq",p[0]+t.interval);
    set("lpf_freq",t.filter);set("lpf_res",t.reso);set("fenv_amt",t.env);set("fenv_d",t.decay);set("fenv_s",12);
    set("aenv_d",t.decay);set("aenv_a",t.attack);set("aenv_s",t.sustain);set("aenv_r",t.release);
    set("sync",n==12);set("spread",n%4*22);set("slop",n%3);
    memset(p+NAME_AT,0,16);memcpy(p+NAME_AT,t.title,strlen(t.title));
   }
   memcpy(labels[n],p+NAME_AT,16);
  }
 }
};
static const Library& library(){static const Library lib;return lib;}
extern "C" int cc_size(){return library().size;}
extern "C" const char* cc_label(int n){return library().labels[n];}
extern "C" int cc_field(int n,int i){
 for(int k=0;k<NPATCH;k++)if(!strcmp(PTAB[k].key,keys[i]))return library().states[n][k];
 return 0;
}
struct Core{
 const mpc_engine_t*e=mpc_engine();void* h=e->create(nullptr);
 ~Core(){e->destroy(h);}
 void recall(int j){
 cc_restore(h,library().states[j],j);
 }
 void setraw(const char*k,double v){char b[48];snprintf(b,sizeof b,"%.7f",v);e->set_param(h,k,b);}
 void set(int i,double v){setraw(keys[i],stepped[i]?round(v):v);}
 void midi(const uint8_t*m){e->midi(h,m,3);}
 void render(float*out,int n){int16_t b[256]{};e->render(h,b,n);for(int i=0;i<2*n;i++)out[i]=b[i]/32768.f;}
};
struct Synth:Core{
 double ratio=1,phase=0,bpm=0;bool running=false;float level=1,pan=.5,prev[2]{},next[2]{};
};
extern "C" {
Synth* ju_new(){return new Synth{};}
void ju_drop(Synth*p){delete p;}
void ju_newrate(Synth*p,double rate){p->ratio=(MODEL==3?38461.5384615:44100.)/rate;p->phase=0;}
void ju_recall(Synth*p,int j){p->recall(j);}
void ju_set(Synth*p,int i,float x){
 auto k=keys[i];double v=lo[i]+x*(hi[i]-lo[i]);int value=lround(v);
 if(!strcmp(k,"level"))p->level=v;
 else if(MODEL!=3&&!strcmp(k,"pan"))p->pan=x;
 else if(!strcmp(k,"panic")||!strcmp(k,"mod")||!strcmp(k,"pitch")||!strcmp(k,"pedal")){
  uint8_t m[3]={176,1,(uint8_t)value};
  if(*k=='p'&&k[1]=='i'){value+=8192;m[0]=224;m[1]=value&127;m[2]=value>>7;}
  if(*k=='p'&&k[1]=='e'){m[1]=64;m[2]=127*value;}
  if(*k=='p'&&k[1]=='a'){if(!value)return;m[1]=123;m[2]=0;}
  p->midi(m);
 }else p->set(i,v);
}
void ju_midi(Synth*p,const uint8_t*m){p->midi(m);}
void ju_song(Synth*p,double beat,double bpm,int playing){
 if(bpm>1&&p->bpm!=bpm){p->setraw("lfo_bpm",bpm);p->bpm=bpm;}
 if(p->running!=bool(playing)){p->setraw("transport",playing);p->running=playing;}
}
void ju_render(Synth*p,float*l,float*r,int n){
 unsigned csr=__builtin_ia32_stmxcsr();__builtin_ia32_ldmxcsr(csr|0x8040);
 float b[256]{};int count=int(p->phase+n*p->ratio);if(count)p->render(b,count);
 int j=0;float a=p->level*std::min(1.f,2-2*p->pan),z=p->level*std::min(1.f,2*p->pan);
 for(int i=0;i<n;i++){
  double t=p->phase+(i+1)*p->ratio;
  while(j<int(t)){for(int c=0;c<2;c++){p->prev[c]=p->next[c];p->next[c]=b[2*j+c];}j++;}
  float f=t-j;l[i]=a*(p->prev[0]+f*(p->next[0]-p->prev[0]));r[i]=z*(p->prev[1]+f*(p->next[1]-p->prev[1]));
 }
 p->phase+=n*p->ratio-count;__builtin_ia32_ldmxcsr(csr);
}
}
#if defined(__linux__) && defined(__GLIBC__)
extern "C" void* __dso_handle;
extern "C" void __cxa_finalize(void*);
__attribute__((destructor)) static void finalize_module(){__cxa_finalize(&__dso_handle);}
#endif
