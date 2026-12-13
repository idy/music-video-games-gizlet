"""Render the original Lanterns score. No sound libraries or recordings are fetched.

uv run --with numpy --with scipy python scripts/score.py
Requires FFmpeg with libopus. Regeneration is optional. All cues ship pre-rendered.
"""
import json
import subprocess
from pathlib import Path
import numpy as np
from scipy import signal

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "assets/score"
RATE = 24000
PI = np.pi
rng = np.random.default_rng(4298)


def smooth(t):
    x = np.clip(t, 0, 1)
    return x * x * (3 - 2*x)


def filt(v, band):
    return signal.sosfilt(signal.butter(2, band, btype='bandpass', fs=RATE, output='sos'),v)


def clock(duration):
    return np.arange(round(duration*RATE)) / RATE


def hall():
    t = clock(3.3)
    h = []
    for ch in (0, 1):
        v = filt(rng.normal(size=t.size),[120,4800]) * np.exp(-2.25*t)*smooth((t-.025)/.038)
        v *= .75 / np.linalg.norm(v)
        for a, gain in [(0.029,.37),(.041,.29),(.077,.18),(.169,.12),(.33,.085)]:
            v[round((a+ch*rng.uniform(-.007,.007))*RATE)] += gain
        h.append(v)
    return h


IR = hall()


class Score:
    def __init__(self, duration):
        self.duration = duration
        self.v = np.zeros((len(clock(duration+4)),2))

    def put(self, sec, data, vol, pan=0):
        at = round(sec*RATE)
        left = max(0,-at)
        count = min(len(self.v)-max(at,0),len(data)-left)
        if count <= 0:
            return
        data = data[left:left+count]*vol
        self.v[max(at,0):max(at,0)+count] += data[:,None]*np.sqrt([1-pan,1+pan])

    def piano(self, sec, pitch, vel=.16, length=3.8, pan=None):
        t=clock(length)
        freq=440*2**((pitch-69)/12)
        # Each string has its own dispersion and drift. Higher partials die away earlier.
        x=np.zeros_like(t)
        for h,g in enumerate([1,.55,.32,.15,.19,.09,.042,.033,.019,.014],1):
            f=freq*h*(1+.000057*h*h)
            if f>9700: break
            phase=2*PI*f*t+0.012*h
            part = np.sin(phase)*.51+np.sin(phase*1.0008+.07)*.265+np.sin(phase*.99905-.05)*.225
            decay=(.63+.18*h+.023*h*h)*(.65+freq/750)
            x+=g*part*np.exp(-decay*t)*(1+.2*np.exp(-12*t))
        x+=filt(rng.normal(size=t.size),[300,3900])*.042*np.exp(-55*t)
        x+=.12*np.exp(-16*t)*np.sin(2*PI*113*t)
        self.put(sec,x*smooth(t/.005)*smooth((length-t)/.22),vel,
                 np.clip((pitch-61)*.019,-.56,.56) if pan is None else pan)

    def bow(self, sec, notes, dur, vel=.065, attack=.47, release=.66, brass=False):
        # Detuned desks, independent bow pressure and vibrato, left/right seating.
        t=clock(dur+release)
        env=smooth(t/attack)*smooth((dur+release-t)/release)
        env*=.82+.18*np.sin(PI*t/dur)
        for j,n in enumerate(notes):
            f=440*2**((n-69)/12)
            pan=np.clip((j-.5*len(notes))*.2,-.63,.63)
            for k in [-1,1]:
                rate=rng.uniform(4.7,5.45)
                phase=2*PI*f*(1+k*rng.uniform(.0011,.0028))*t + rng.uniform(0,2*PI)
                phase+=np.sin(t*rate*2*PI)*(f*.00056)*smooth(t/.6)
                phase+=np.sin(t*4+rng.uniform(0,6))*.28
                x=np.zeros_like(t)
                for h in range(1,10):
                    if f*h>7300:break
                    a=(1. if h<4 else .75) / h**(1.22 if not brass else .86)
                    x+=a*np.sin(h*phase+h*.3)
                x=filt(x,[max(41,f*.46),min(8100,5.8*f+920)])
                self.put(sec,x*env*(1+.10*np.sin(4.9*t+j)),vel*.60,np.clip(pan+k*.28,-.89,.89))

    def wind(self, sec, dur, vol, reverse=False):
        t=clock(dur)
        env=smooth(t/(dur*.45)) * smooth((dur-t)/(.48*dur))
        if reverse: env = (t/dur)**3*smooth((dur-t)/.08)
        for p in [-.82,.82]:
            noise=rng.normal(size=t.size)
            w=filt(noise,[76,560])+.12*filt(noise,[1800,7000])
            self.put(sec,w*env,vol,p)

    def swell(self, sec, vel=1.):
        self.wind(sec-2.36,2.4,.23*vel,True)
        t=clock(3.2)
        x=np.sin(2*PI*(49*t+1.16*(1-np.exp(-65*t))))*.63
        x+=np.sin(2*PI*73.4*t)*.32+filt(rng.normal(size=t.size),[67,234])*.63
        self.put(sec,x*smooth(t/.006)*np.exp(-3.2*t),.52*vel)
        self.put(sec,filt(rng.normal(size=t.size),[2500,9500])*np.exp(-2.5*t)*smooth(t/.015),.09*vel,.17)

    def melody(self, seq, gain=1.):
        for a,m,v in seq:self.piano(a,m,v*gain)

    def pad(self, start, steps, gain=1.):
        for sec,dur,bass,notes in steps:
            self.bow(start+sec,[bass,bass+12]+notes,dur,.058*gain,min(dur/2,.61))
            self.piano(start+sec+.03,bass+12,.13*gain)
            for j,k in enumerate(notes):self.piano(start+sec+.18+j*.21,k,.066*gain)

    def mix(self, loop=False):
        y=self.v.copy()
        for ch in (0,1):
            y[:,ch]+=.38*signal.fftconvolve(self.v[:,ch]*.6+self.v[:,1-ch]*.4,IR[ch])[:len(y)]
        n=round(self.duration*RATE)
        if loop: y[:len(y)-n]+=y[n:]
        y=y[:n]
        if not loop:
            t=clock(self.duration)
            y*= (smooth(t/.05)*smooth((self.duration-t)/.75))[:,None]
        return np.tanh(y*1.3)

    def export(self,name):
        y=self.mix()
        print(name,len(y)/RATE,'seconds, power',round(20*np.log10(np.sqrt(np.mean(y*y))),2))
        subprocess.run(['ffmpeg','-nostdin','-y','-v','error','-f','f32le','-ar',str(RATE),
            '-ac','2','-i','pipe:0','-ar','48000','-c:a','libopus','-b:a','144k',
            str(OUT/(name+'.ogg'))],input=y.astype('<f4').tobytes(),check=True)

    def layer(self,name,level,loop=False):
        y=self.mix(loop).mean(1)
        y*=level/max(.0001,np.sqrt(np.mean(y*y)))
        (np.clip(y,-.94,.94)*32767.).astype('<i2').tofile(OUT/(name+'.pcm'))


G=[55,59,62,69]; C=[52,55,59,62]; E=[55,59,64,66]; D=[54,57,62,64]
# A five-note question. The final cue answers it one octave higher.
theme=[(.23,71,.24),(1.04,74,.19),(1.66,69,.2),(2.68,67,.14),(3.69,64,.15)]
menu=Score(24)
for bar,(bass,notes) in enumerate([(31,G),(26,D),(28,E),(24,C),(31,G),(35,E),(24,C),(26,D)]):
    menu.bow(bar*3,[bass+12]+notes,2.97,.036,.69)
    for j,n in enumerate([bass+12,notes[0],notes[2],notes[1],notes[3],notes[2]]):
        menu.piano(bar*3+j*.5,n,.148 if not j else .065,length=2.8)
for offset,d in [(0,0),(6,-3),(12,5),(18,0)]:
    for t,p,v in theme:menu.piano(t+offset,p+d if d!=-3 else {71:67,74:71,69:66,67:64,64:62}[p],v*.8)
menu.layer('theme',.088,True)

open_=Score(12)
open_.wind(-1,10,.078)
open_.melody(theme,1.16)
open_.pad(0,[(0,3,31,G),(3,2.5,24,C)],.69)
open_.piano(5.42,66,.084,2.2,-.61)
open_.piano(6.55,59,.21,5.,.26)
open_.bow(6.94,[28,40,59,66,67],4.04,.062,1.58)
open_.melody([(8.12,64,.13),(8.89,66,.116),(9.82,69,.095)])
open_.wind(8.9,3,.13,True)
open_.export('pier')
night=Score(10)
night.wind(-2,12,.105)
night.bow(.12,[24,36,52,55,62],3.56,.059,1.28)
night.melody([(.53,71,.19),(1.61,74,.145),(2.42,69,.12),(4.08,67,.14),(6.36,64,.22)])
night.piano(4.42,40,.16,4.)
night.bow(5.69,[40,47,55,59,66],3.3,.064,1.38)
night.wind(6.54,3.25,.17,True)
night.export('night')
snow=Score(12)
snow.bow(0,[31,43,55,62,66],3.12,.047,.47)
snow.melody([(.36,79,.18),(1.16,83,.095),(2.06,81,.08),(3.21,78,.08),(4.92,71,.153),(6.41,69,.129),(6.96,67,.096),(8.37,64,.13),(10.34,62,.08)])
snow.wind(.6,8,.083)
snow.bow(6.8,[28,43,59,62],4.22,.062,2.)
snow.export('snow')
dawn=Score(21)
dawn.wind(-2,10.36,.076)
dawn.melody(theme,.93)
dawn.piano(.24,40,.16,4.)
dawn.bow(.14,[40,47,59,66],3.04,.023,1.5)
dawn.piano(4.11,55,.19,3.)
dawn.piano(5.44,62,.155,3.)
dawn.piano(6.08,71,.124,3.)
dawn.piano(7.01,74,.12,2.)
dawn.bow(5.8,[38,45,57,62,64],2.06,.042,1.65,.14)
dawn.swell(8.16,1.05)
for t,dur,bass,n in [(8.16,2.47,31,G),(10.63,2.47,35,[54,59,62,67]),(13.10,2.47,24,C),(15.57,2.47,26,D),(18.04,2.9,31,G)]:
    dawn.bow(t-.085,[bass,bass+12]+n,dur,.081 if t<18 else .055,.21,1.)
    dawn.bow(t,[bass+12,bass+19],dur,.061,.43,.55,True)
    for j,m in enumerate([bass+12,n[0],n[1],n[2],n[3],n[2],n[1],n[2]]):
        dawn.piano(t+j*.307,m,.141 if not j else .081,2.64)
    if t<18:dawn.swell(t,.34)
for t,d,n in [(8.16,1.25,83),(9.39,.64,86),(10.01,.62,81),(10.63,1.82,79),(12.49,.61,78),(13.1,1.21,76),(14.34,.61,79),(14.95,.62,83),(15.57,1.33,81),(16.89,1.15,78),(18.04,2.2,79)]:
    dawn.bow(t,[n-12,n],d,.051,.16,.36)
    dawn.piano(t,n,.17,2.61)
dawn.export('dawn')

# Sparse overlays line up with the original releases. Keep the vocal free.
for name,at,length,key,hit in [('matter',71,20,-2,86.55),('spectrum',123,22,0,140.85),('penguin',94,17,0,106.8)]:
    x=Score(length)
    x.wind(0,length,.057)
    notes = [67,71,74,76,71,69] if name!='penguin' else [76,79,83,79,74,76]
    for i,n in enumerate(notes):
        x.piano(.96+i*(hit-at-3)/6,n+key,.12 if i%3==0 else .082,3.7)
    x.bow(.32,[43+key,55+key],(hit-at)*.58,.035,1.52,1.12)
    x.swell(hit-at,.76)
    x.bow(hit-at,[31+key,43+key,55+key,62+key],2.94,.058,.16)
    x.layer(name,.049)
for name,length in [('matter',8),('spectrum',8),('penguin',6)]:
    x=Score(length)
    chord=[39,46,55,58,63] if name=='matter' else [31,43,55,62,67]
    x.swell(1.38,.75)
    x.bow(1.19,chord,length-2.,.077,.34)
    for i,n in enumerate([chord[2],chord[3],chord[4],chord[3]+12]):
        x.piano(1.4+i*.6,n,.16,3.)
    x.layer(name+'-sky',.055)
