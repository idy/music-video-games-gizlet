"""Build offline battle charts and audio from the local Haivivi Music folder.
Run uv run --with numpy --with scipy python scripts/library.py PATH/TO/Music.
No network, speech transcription, or song fetching is performed.
"""
import concurrent.futures as futures
import json
import os
from pathlib import Path
import re
import subprocess
import sys

import numpy as np
from scipy import signal, ndimage

ROOT = Path(__file__).resolve().parent.parent
DEST = ROOT / 'assets/tracks'
SYSTEMS = [
    ('English/STEM Institute','STEM Institute','科学学院'),
    ('English/Little Science Songs','Little Science','科学探索'),
    ('简体中文/科学儿歌','Science in Chinese','科学儿歌'),
    ('English/Animal Moves','Animal Moves','动物律动'),
    ('简体中文/动物律动','Animal Moves in Chinese','动物律动'),
    ('English/Bug Beat and Animal Feet','Bug Beat','虫虫节拍'),
    ('English/Sing and Learn English','Sing English','唱着学英语'),
    ('English/Everyday Words to Sing','Everyday Words','日常单词'),
    ('English/Verb Forms & Plurals Sing It Again!','Verb Forms & Plurals','时态和复数'),
    ('English/Good Habit Songs','Good Habits','好习惯儿歌'),
    ('简体中文/好习惯儿歌','Good Habits in Chinese','好习惯儿歌'),
    ('English/Healthy Me Songs','Healthy Me','健康歌'),
    ('简体中文/健康歌','Health in Chinese','健康歌'),
    ('English/Goodnight Lullabies','Goodnight','晚安摇篮曲'),
    ('简体中文/晚安摇篮曲','Goodnight in Chinese','晚安摇篮曲'),
]
ORIGINALS = ['Solid, Liquid, Gas, Plasma', 'Slide Down the Spectrum','Penguin Step Party']
FEATURED = ['matter','spectrum','penguin']


def pulse(y):
    # 100 Hz positive spectral flux, plus a bass-sensitive curve. Normalize
    # against the local floor so a quiet bridge can still carry the player.
    x=np.lib.stride_tricks.sliding_window_view(np.pad(y,(256,256)),512)[::120]
    mag=np.abs(np.fft.rfft(x*np.hanning(512),axis=1)).astype(np.float32)
    mag=np.log1p(13*mag)
    d=np.maximum(0.,np.diff(mag,axis=0))
    flux=d[:,1:169].mean(1)+d[:,2:10].mean(1)*.4
    raw=np.maximum(0.,flux-ndimage.uniform_filter1d(flux,25)*.69)
    curve=ndimage.gaussian_filter1d(raw,1.28)
    z=curve/(ndimage.uniform_filter1d(curve,270)+.2*curve.mean()+1e-6)
    # Tempo prior and harmonic autocorrelation. Track each eight-second
    # neighbourhood from a global pulse, then trace a smooth path over onsets.
    ac=signal.correlate(z-z.mean(),z-z.mean(),mode='full',method='fft')[len(z)-1:]
    lags=np.arange(33,91)
    prior=np.exp(-.5*(np.log2(lags/51.)/.58)**2)
    lag=int(lags[np.argmax((ac[lags]+.48*ac[lags*2]+.18*ac[lags*3])*prior)])
    score=np.zeros(len(z)); back=np.zeros(len(z),dtype=int)
    # Vectorized by blocks shorter than the smallest legal beat separation.
    steps=np.arange(round(lag*.7),round(lag*1.34)+1)
    penalty=25.*np.log(steps/lag)**2
    for i in range(0,len(z),steps[0]):
        ids=np.arange(i,min(i+steps[0],len(z)))
        lookup=ids[:,None]-steps
        values=np.where(lookup>=0,score[lookup],0.)-penalty
        ix=np.argmax(values,axis=1)
        score[ids]=np.minimum(4.,z[ids])+np.maximum(0.,values[np.arange(len(ids)),ix])
        back[ids]=ids-steps[ix]
    last=len(z)-2*lag+int(np.argmax(score[-2*lag:]))
    route=[]
    while last>0:
        route.append(last)
        last=back[last]
    frames=np.array(route[::-1])
    return frames/100,curve[frames],lag


def make(row):
    idx,path=row
    audio=path if idx<3 else DEST/f'{idx:03}.ogg'
    if idx>=3 and not audio.exists():
        subprocess.run(['ffmpeg','-nostdin','-v','error','-y','-i',str(path),'-map','0:a:0',
                        '-vn','-ar','48000','-ac','2','-c:a','libopus','-application','lowdelay',
                        '-b:a','64k','-vbr','constrained','-compression_level','7',str(audio)],check=True)
    data=subprocess.check_output(['ffmpeg','-nostdin','-v','error','-xerror','-i',str(audio),'-f','f32le','-ac','1','-ar','12000','-'])
    y=np.frombuffer(data,dtype='<f4')
    beats,amps,lag=pulse(y)
    dur=len(y)/12000.
    if idx<3:
        song=json.loads((ROOT/'assets/charts'/(FEATURED[idx]+'.json')).read_text())
        measured=np.array(song['beats'])
        amps=np.interp(measured,beats,amps)
        beats=measured
    # Four-lane phrases repeat with a hand swap. Density follows measured
    # musical energy. The opening introduces one control at a time.
    rng=np.random.default_rng(1207+idx)
    motifs=[[0,1,3,2,0,3,1,2],[3,2,0,1,3,0,2,1],[1,3,1,2,0,3,0,2],
            [0,2,1,3,2,1,3,0],[3,0,1,2,0,3,2,1],[2,1,3,0,2,3,1,0]]
    levels=np.percentile(amps,[32,68,86])
    notes=[]
    motif=motifs[idx%len(motifs)]
    beat_idx=0
    for i,t in enumerate(beats):
        if t<3.5 or t>dur-2.:continue
        if i%16==0:motif=motifs[int(rng.integers(len(motifs)))]
        if (t<14 or (amps[max(0,i-2):i+3].mean()<levels[0] and t<dur*.78)) and i%2: continue
        if notes and t-notes[-1]['t']<.31:continue
        lane=[0,1,2,3][beat_idx] if beat_idx<4 else motif[beat_idx%8]
        if notes and notes[-1]['lane']==lane:lane=3-lane
        pair=(i%4==0 and t>20 and amps[i]>levels[1] and t<dur-4)
        flags=int(amps[i]>levels[2])+int(pair)*2
        notes.append(dict(t=round(float(t),4),lane=lane,flags=flags))
        if pair:notes.append(dict(t=round(float(t),4),lane=3-lane,flags=flags))
        beat_idx+=1
    assert len(notes)>16 and len(beats)>20
    chart=dict(duration=round(dur,5),beats=[round(float(x),4) for x in beats],notes=notes,lyrics=[])
    (DEST/f'{idx:03}.json').write_text(json.dumps(chart,separators=(',',':'))+'\n')
    return {'title':re.sub('^\\d+ ','',path.stem),'seconds':round(dur,3),'bpm':round(6000/lag),'count':len(notes)}


if __name__=='__main__':
    base=Path(sys.argv[1])
    files=[next((base/'English').glob('*/* '+title+'.ogg')) for title in ORIGINALS]
    systems=[dict(en='Lanterns',zh='灯火之旅',cn=False,tracks=[0,1,2])]
    for rel,en,zh in SYSTEMS:
        members=[]
        for f in sorted((base/rel).glob('*.ogg')):
            if f not in files:files.append(f)
            members.append(files.index(f))
        assert members,rel
        systems.append(dict(en=en,zh=zh,cn=rel.startswith('简体'),tracks=members))
    assert len(files)==147
    DEST.mkdir(exist_ok=True)
    with futures.ThreadPoolExecutor(max_workers=6) as pool:
        rows=[]
        for idx,row in enumerate(pool.map(make,enumerate(files))):
            print(idx,row['title'],row['seconds'],row['bpm'],row['count'],flush=True)
            rows.append(row)
    (ROOT/'assets/library.json').write_text(json.dumps(dict(systems=systems,tracks=rows),ensure_ascii=False,indent=2)+'\n',encoding='utf-8')
