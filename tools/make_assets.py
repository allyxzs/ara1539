#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic)."""
import os
from PIL import Image, ImageDraw, ImageFont
ROOT=os.path.join(os.path.dirname(os.path.abspath(__file__)),"..")
ACCENT="#2dd4bf"; TITLE="ARA 1539 · Medical Leave Notebook"; HERO="Total leave days"
def font(s,b=False):
    p="/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if b else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    return ImageFont.truetype(p,s) if os.path.exists(p) else ImageFont.load_default()
def hx(c): return tuple(int(c[i:i+2],16) for i in (1,3,5))
def frame(t=0.0):
    W,H=1200,750; img=Image.new("RGB",(W,H),(10,15,22)); d=ImageDraw.Draw(img,"RGBA")
    for y in range(H): d.line([(0,y),(W,y)],fill=(10+int(8*y/H),15+int(12*y/H),22+int(16*y/H)))
    d.ellipse([-180,-220,420,320],fill=hx(ACCENT)+(55,)); d.ellipse([820,420,1360,900],fill=hx(ACCENT)+(40,))
    d.rounded_rectangle([48,36,640,92],28,fill=(255,255,255,18),outline=(255,255,255,45))
    d.text((72,50),TITLE,font=font(25,True),fill=(238,244,251))
    for i,lab in enumerate(["EN","PT","ES"]):
        x=930+i*72; d.rounded_rectangle([x,36,x+60,92],28,fill=hx(ACCENT) if i==0 else (255,255,255,20))
        d.text((x+16,52),lab,font=font(20,True),fill=(10,15,22) if i==0 else (220,232,243))
    d.text((52,118),HERO,font=font(30,True),fill=(240,246,252))
    d.rounded_rectangle([48,180,700,690],32,fill=(255,255,255,16),outline=hx(ACCENT)+(220,),width=3)
    ui="calendar"
    if ui=="gauge":
        d.arc([170,250,570,650],180,360,fill=hx(ACCENT),width=42)
        import math; ang=math.radians(180+140*(0.7+0.2*t)); cx,cy=370,450
        d.line([(cx,cy),(cx+170*math.cos(ang),cy+170*math.sin(ang))],fill=(255,255,255),width=14)
        d.ellipse([cx-22,cy-22,cx+22,cy+22],fill=hx(ACCENT))
        d.text((300,520),"19 pts",font=font(64,True),fill=(255,255,255))
    elif ui=="key":
        d.ellipse([130,300,330,500],outline=hx(ACCENT),width=34)
        d.line([(320,400),(620,400)],fill=hx(ACCENT),width=34); d.line([(520,400),(520,500)],fill=hx(ACCENT),width=30); d.line([(620,400),(620,480)],fill=hx(ACCENT),width=30)
        d.text((150,560),"50% ready",font=font(56,True),fill=(255,255,255))
    elif ui=="folder":
        d.rounded_rectangle([120,280,640,620],26,fill=(255,255,255,22),outline=hx(ACCENT),width=5)
        d.rounded_rectangle([120,240,360,300],20,fill=hx(ACCENT))
        for i in range(4):
            y=350+i*62; d.rounded_rectangle([170,y,600,y+34],17,fill=(255,255,255,30))
            d.rounded_rectangle([170,y,170+430*(0.45+0.12*i)*(0.85+0.15*t),y+34],17,fill=hx(ACCENT))
    elif ui=="cross":
        d.rectangle([320,250,430,590],fill=hx(ACCENT)); d.rectangle([205,365,545,480],fill=hx(ACCENT))
        d.line([(150,430),(300,430),(340,360),(400,500),(440,430),(610,430)],fill=(10,15,22),width=12,joint="curve")
        d.text((230,610),"20 days",font=font(54,True),fill=(255,255,255))
    elif ui=="calendar":
        for r in range(4):
            for c in range(6):
                x,y=110+c*92,240+r*92; on=(r*6+c)%5 in (1,3)
                d.rounded_rectangle([x,y,x+76,y+76],16,fill=hx(ACCENT)+(200,) if on else (255,255,255,22))
        d.text((150,630),"32 days",font=font(54,True),fill=(255,255,255))
    else:
        d.polygon([(110,600),(640,600),(640,300)],fill=hx(ACCENT)+(90,),outline=hx(ACCENT))
        d.ellipse([300,300,370,370],fill=(255,255,255)); d.line([(335,375),(335,470),(430,470),(490,560)],fill=(255,255,255),width=22,joint="curve")
        d.arc([230,420,470,660],90,330,fill=hx(ACCENT),width=20)
    cards=[("LOCAL","127.0.0.1:15390"),("LANGUAGES","EN · PT · ES"),("PRIVACY","offline")]
    for i,(lab,val) in enumerate(cards):
        y=180+i*132; d.rounded_rectangle([732,y,1152,y+112],28,fill=(255,255,255,18),outline=(255,255,255,45))
        d.text((762,y+18),lab,font=font(19,True),fill=hx(ACCENT)); d.text((762,y+48),val,font=font(34,True),fill=(255,255,255))
    d.rounded_rectangle([48,712,1152,726],7,fill=(255,255,255,28))
    d.rounded_rectangle([48,712,48+1104*t,726],7,fill=hx(ACCENT))
    return img
def main():
    os.makedirs(os.path.join(ROOT,"assets"),exist_ok=True)
    frame(0.35).save(os.path.join(ROOT,"assets","print.png"))
    fr=[frame(i/11) for i in range(12)]
    fr[0].save(os.path.join(ROOT,"assets","demo.gif"),save_all=True,append_images=fr[1:],duration=140,loop=0)
    print("assets ok")
if __name__=="__main__": main()
