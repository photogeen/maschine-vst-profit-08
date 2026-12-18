const N:usize=112;const SLOT:usize=1;
static SPECS:[Spec;N]=[
Spec{key:"bank",name:"BANK",lo:0.0,hi:1.0,options:&["FACTORY 1", "FACTORY 2"],stepped:true},
Spec{key:"preset",name:"PRESET",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"level",name:"MASTER",lo:0.0,hi:1.5,options:&[],stepped:false},
Spec{key:"quality",name:"QUALITY",lo:0.0,hi:1.0,options:&["Eco", "High"],stepped:true},
Spec{key:"lpf_freq",name:"LPF FREQ",lo:0.0,hi:164.0,options:&[],stepped:true},
Spec{key:"lpf_res",name:"RESONANCE",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"fenv_amt",name:"FENV AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"spread",name:"PAN SPREAD",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"osc1_freq",name:"OSC1 FREQ",lo:0.0,hi:120.0,options:&[],stepped:true},
Spec{key:"osc1_fine",name:"OSC1 FINE",lo:0.0,hi:100.0,options:&[],stepped:true},
Spec{key:"osc1_shape",name:"OSC1 SHAPE",lo:0.0,hi:103.0,options:&[],stepped:true},
Spec{key:"osc1_glide",name:"OSC1 GLIDE",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"osc1_key",name:"OSC1 KEYBD",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"sync",name:"SYNC 2>1",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"osc_mix",name:"OSC MIX",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"noise",name:"NOISE",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"osc2_freq",name:"OSC2 FREQ",lo:0.0,hi:120.0,options:&[],stepped:true},
Spec{key:"osc2_fine",name:"OSC2 FINE",lo:0.0,hi:100.0,options:&[],stepped:true},
Spec{key:"osc2_shape",name:"OSC2 SHAPE",lo:0.0,hi:103.0,options:&[],stepped:true},
Spec{key:"osc2_glide",name:"OSC2 GLIDE",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"osc2_key",name:"OSC2 KEYBD",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"glide_mode",name:"GLIDE MODE",lo:0.0,hi:3.0,options:&["Fixed Rate", "Fixed Rate A", "Fixed Time", "Fixed Time A"],stepped:true},
Spec{key:"slop",name:"OSC SLOP",lo:0.0,hi:5.0,options:&[],stepped:true},
Spec{key:"bend_range",name:"BEND RANGE",lo:0.0,hi:12.0,options:&[],stepped:true},
Spec{key:"poles",name:"4 POLE",lo:0.0,hi:1.0,options:&["2 Pole", "4 Pole"],stepped:true},
Spec{key:"lpf_key",name:"LPF KEY AMT",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"lpf_audmod",name:"AUDIO MOD",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"fenv_a",name:"FENV ATTACK",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"fenv_d",name:"FENV DECAY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"fenv_s",name:"FENV SUSTAIN",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"fenv_r",name:"FENV RELEASE",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"fenv_vel",name:"FENV VELOCITY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"voice_vol",name:"VOICE VOLUME",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"vca_env",name:"VCA ENV AMT",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"vca_vel",name:"VCA VELOCITY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"aenv_delay",name:"AENV DELAY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"aenv_a",name:"AENV ATTACK",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"aenv_d",name:"AENV DECAY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"aenv_s",name:"AENV SUSTAIN",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"aenv_r",name:"AENV RELEASE",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"env3_dest",name:"ENV3 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"env3_amt",name:"ENV3 AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"env3_vel",name:"ENV3 VELOCITY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"env3_delay",name:"ENV3 DELAY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"env3_a",name:"ENV3 ATTACK",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"env3_d",name:"ENV3 DECAY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"env3_s",name:"ENV3 SUSTAIN",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"env3_r",name:"ENV3 RELEASE",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"lfo1_freq",name:"LFO1 FREQ",lo:0.0,hi:166.0,options:&[],stepped:true},
Spec{key:"lfo1_shape",name:"LFO1 SHAPE",lo:0.0,hi:4.0,options:&["Triangle", "Rev Saw", "Sawtooth", "Square", "Random"],stepped:true},
Spec{key:"lfo1_amt",name:"LFO1 AMT",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"lfo1_dest",name:"LFO1 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"lfo1_sync",name:"LFO1 KEYSYNC",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"wheel_amt",name:"MODWHEEL AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"wheel_dest",name:"MODWHEEL DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"mod",name:"MOD WHEEL",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"lfo2_freq",name:"LFO2 FREQ",lo:0.0,hi:166.0,options:&[],stepped:true},
Spec{key:"lfo2_shape",name:"LFO2 SHAPE",lo:0.0,hi:4.0,options:&["Triangle", "Rev Saw", "Sawtooth", "Square", "Random"],stepped:true},
Spec{key:"lfo2_amt",name:"LFO2 AMT",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"lfo2_dest",name:"LFO2 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"lfo2_sync",name:"LFO2 KEYSYNC",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"vel_amt",name:"VELOCITY AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"vel_dest",name:"VELOCITY DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"pedal",name:"PEDAL",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"lfo3_freq",name:"LFO3 FREQ",lo:0.0,hi:166.0,options:&[],stepped:true},
Spec{key:"lfo3_shape",name:"LFO3 SHAPE",lo:0.0,hi:4.0,options:&["Triangle", "Rev Saw", "Sawtooth", "Square", "Random"],stepped:true},
Spec{key:"lfo3_amt",name:"LFO3 AMT",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"lfo3_dest",name:"LFO3 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"lfo3_sync",name:"LFO3 KEYSYNC",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"press_amt",name:"PRESSURE AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"press_dest",name:"PRESSURE DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"pitch",name:"PITCH",lo:-8192.0,hi:8191.0,options:&[],stepped:true},
Spec{key:"lfo4_freq",name:"LFO4 FREQ",lo:0.0,hi:166.0,options:&[],stepped:true},
Spec{key:"lfo4_shape",name:"LFO4 SHAPE",lo:0.0,hi:4.0,options:&["Triangle", "Rev Saw", "Sawtooth", "Square", "Random"],stepped:true},
Spec{key:"lfo4_amt",name:"LFO4 AMT",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"lfo4_dest",name:"LFO4 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"lfo4_sync",name:"LFO4 KEYSYNC",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"fenv_delay",name:"FENV DELAY",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"env3_repeat",name:"ENV3 REPEAT",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"panic",name:"PANIC",lo:0.0,hi:1.0,options:&["Off", "On"],stepped:true},
Spec{key:"mod1_src",name:"MOD1 SOURCE",lo:0.0,hi:20.0,options:&["Off", "Seq 1", "Seq 2", "Seq 3", "Seq 4", "LFO 1", "LFO 2", "LFO 3", "LFO 4", "Filter Env", "Amp Env", "Env 3", "Pitch Bend", "Mod Wheel", "Pressure", "Breath", "Foot", "Expression", "Velocity", "Note Num", "Noise"],stepped:true},
Spec{key:"mod1_amt",name:"MOD1 AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"mod1_dest",name:"MOD1 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"mod2_src",name:"MOD2 SOURCE",lo:0.0,hi:20.0,options:&["Off", "Seq 1", "Seq 2", "Seq 3", "Seq 4", "LFO 1", "LFO 2", "LFO 3", "LFO 4", "Filter Env", "Amp Env", "Env 3", "Pitch Bend", "Mod Wheel", "Pressure", "Breath", "Foot", "Expression", "Velocity", "Note Num", "Noise"],stepped:true},
Spec{key:"mod2_amt",name:"MOD2 AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"mod2_dest",name:"MOD2 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"foot_amt",name:"FOOT AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"foot_dest",name:"FOOT DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"mod3_src",name:"MOD3 SOURCE",lo:0.0,hi:20.0,options:&["Off", "Seq 1", "Seq 2", "Seq 3", "Seq 4", "LFO 1", "LFO 2", "LFO 3", "LFO 4", "Filter Env", "Amp Env", "Env 3", "Pitch Bend", "Mod Wheel", "Pressure", "Breath", "Foot", "Expression", "Velocity", "Note Num", "Noise"],stepped:true},
Spec{key:"mod3_amt",name:"MOD3 AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"mod3_dest",name:"MOD3 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"mod4_src",name:"MOD4 SOURCE",lo:0.0,hi:20.0,options:&["Off", "Seq 1", "Seq 2", "Seq 3", "Seq 4", "LFO 1", "LFO 2", "LFO 3", "LFO 4", "Filter Env", "Amp Env", "Env 3", "Pitch Bend", "Mod Wheel", "Pressure", "Breath", "Foot", "Expression", "Velocity", "Note Num", "Noise"],stepped:true},
Spec{key:"mod4_amt",name:"MOD4 AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"mod4_dest",name:"MOD4 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"breath_amt",name:"BREATH AMT",lo:0.0,hi:254.0,options:&[],stepped:true},
Spec{key:"breath_dest",name:"BREATH DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"arp",name:"ARPEGGIATOR",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"arp_mode",name:"ARP MODE",lo:0.0,hi:14.0,options:&["Up", "Down", "Up/Down", "Assign", "Random", "2 Oct Up", "2 Oct Down", "2 Oct Up/Down", "2 Oct Assign", "2 Oct Random", "3 Oct Up", "3 Oct Down", "3 Oct Up/Down", "3 Oct Assign", "3 Oct Random"],stepped:true},
Spec{key:"tempo",name:"BPM",lo:30.0,hi:250.0,options:&[],stepped:true},
Spec{key:"clock_div",name:"CLOCK DIV",lo:0.0,hi:12.0,options:&["Half", "Quarter", "Eighth", "8 half", "8 swing", "8 trip", "16th", "16 half", "16 swing", "16 trip", "32nd", "32 trip", "64 trip"],stepped:true},
Spec{key:"unison",name:"UNISON",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"unison_mode",name:"UNISON MODE",lo:0.0,hi:4.0,options:&["1 Voice", "All Voices", "Detune 1", "Detune 2", "Detune 3"],stepped:true},
Spec{key:"key_mode",name:"UNISON ASSIGN",lo:0.0,hi:5.0,options:&["Low", "Low Retrig", "High", "High Retrig", "Last", "Last Retrig"],stepped:true},
Spec{key:"pan",name:"PAN",lo:-50.0,hi:50.0,options:&[],stepped:true},
Spec{key:"gseq",name:"GATED SEQ",lo:0.0,hi:1.0,options:&[],stepped:true},
Spec{key:"seq_trig",name:"SEQ TRIGGER",lo:0.0,hi:4.0,options:&["Normal", "Normal NoRst", "No Gate", "NoGate NoRst", "Key Step"],stepped:true},
Spec{key:"seq1_dest",name:"SEQ1 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"seq2_dest",name:"SEQ2 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"seq3_dest",name:"SEQ3 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"seq4_dest",name:"SEQ4 DEST",lo:0.0,hi:43.0,options:&["Off", "Osc1 Freq", "Osc2 Freq", "Osc1&2 Freq", "Osc Mix", "Noise Level", "Osc1 PW", "Osc2 PW", "Osc1&2 PW", "Filter Freq", "Resonance", "Filter AudMod", "VCA Level", "Pan Spread", "LFO1 Freq", "LFO2 Freq", "LFO3 Freq", "LFO4 Freq", "LFOAll Freq", "LFO1 Amt", "LFO2 Amt", "LFO3 Amt", "LFO4 Amt", "LFOAll Amt", "FltEnv Amt", "AmpEnv Amt", "Env3 Amt", "EnvAll Amt", "Env1 Attack", "Env2 Attack", "Env3 Attack", "EnvAll Attk", "Env1 Decay", "Env2 Decay", "Env3 Decay", "EnvAll Dcy", "Env1 Release", "Env2 Release", "Env3 Release", "EnvAll Rel", "Mod1 Amt", "Mod2 Amt", "Mod3 Amt", "Mod4 Amt"],stepped:true},
Spec{key:"split_point",name:"SPLIT POINT",lo:0.0,hi:127.0,options:&[],stepped:true},
Spec{key:"kbd_mode",name:"KEYBOARD MODE",lo:0.0,hi:2.0,options:&["Normal", "Stack", "Split"],stepped:true},
];
static PATCH:[bool;N]=[false, false, false, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, false, true, true, true, true, true, true, true, false, true, true, true, true, true, true, true, false, true, true, true, true, true, true, true, false, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, true, false, true, true, true, true, true, true, true, true];

extern "C" {
 fn cc_size()->i32;
 fn cc_label(n:i32)->*const c_char;
 fn cc_field(n:i32,i:i32)->i32;
}
fn count()->usize{unsafe{cc_size() as usize}}
fn bank_name(b:usize)->&'static str{
 if count()<10 {["START A","START B"][b]} else {SPECS[0].options[b]}
}
static NAMES:std::sync::LazyLock<Vec<String>>=std::sync::LazyLock::new(||{
 (0..count()*2).map(|j|{
 let s=unsafe{std::ffi::CStr::from_ptr(cc_label(j as i32))}.to_string_lossy();
 let label:String=s.chars().filter(|x|x.is_ascii_graphic()||*x==' ').collect();
 if label.trim().is_empty(){format!("Sound {}",j%count()+1)}else{label.trim().to_owned()}
 }).collect()
});
static BANK:std::sync::LazyLock<Vec<[f64;N]>>=std::sync::LazyLock::new(||{
 (0..count()*2).map(|j| std::array::from_fn(|i|{
 let p=&SPECS[i];
 if i==0{return (j/count()) as f64}
 if i==1{return (j%count()) as f64/(count()-1) as f64}
 let x=match p.key{
 "level"=>0.82,"pitch"|"mod"|"panic"|"pedal"|"quality"=>0.,
 _=>unsafe{cc_field(j as i32,i as i32) as f64}
 };
 ((x-p.lo)/(p.hi-p.lo)).clamp(0.,1.)
 })).collect()
});
fn publish(){
 use std::io::Write;
 use std::os::unix::fs::OpenOptionsExt;
 let path="/tmp/creativecave-profit08-v1.tsv";
 let temp=format!("{path}.{}",std::process::id());
 if let Ok(mut f)=std::fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&temp){
 let rows=(0..2).map(|b|format!("{}\t{}\n",bank_name(b),NAMES[b*count()..(b+1)*count()].join("\t"))).collect::<String>();
 if f.write_all(rows.as_bytes()).is_ok(){let _=std::fs::rename(&temp,path);}
 let _=std::fs::remove_file(temp);
 }
}
