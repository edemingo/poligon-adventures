import sys
from PIL import Image,ImageDraw,ImageFont
UB=sys.argv[1]; K=4
VERDE=(61,224,127)
p,q=[Image.open(f'../fotos/out/letra/{c}.png').convert('RGB') for c in 'pq']
VERDE=p.getpixel((410,556)); print(VERDE)
def fila(cx,cy,n,entre,ancho): return [(cx+(i-(n-1)/2)*entre-ancho/2,cy-21,ancho,42) for i in range(n)]
F1=(fila(640,576,4,154,140),['START','LEVELS','LOAD','EXIT']); F2=(fila(640,300,6,130,120),['RESUME','RESTART','SAVE','LOAD','MENU','EXIT'])
F3=(fila(640,300,5,154,140),['PLAY AGAIN','SAVE','LOAD','MENU','EXIT'])
def texto(d,cx,cy,t,nueva,color,cap=15.5,maximo=None):
    if nueva:
        tam=cap/.7
        f=ImageFont.truetype('ico.ttf',round(tam*K))
        if maximo and f.getlength(t)>maximo*K: f=ImageFont.truetype('ico.ttf',int(tam*K*maximo*K/f.getlength(t)))
        b=f.getbbox(t,anchor='ls'); d.text((cx*K-(b[0]+b[2])/2,cy*K-(b[1]+b[3])/2),t,font=f,fill=color,anchor='ls')
    else: d.text((cx*K,cy*K),t,font=ImageFont.truetype(UB,22*K),fill=color,anchor='mm')
def tapa(im,x0,y0,x1,y1):
    px=im.load()
    for x in range(x0,x1):
        a,b=px[x,y0-1],px[x,y1]
        for y in range(y0,y1):
            t=(y-y0)/(y1-y0); px[x,y]=tuple(int(a[c]*(1-t)+b[c]*t) for c in range(3))
def botones(im,f,modo,on=0):
    if modo==2:
        for x,y,w,h in f[0]: tapa(im,int(x)-1,y-1,int(x+w)+1,y+h+1)
    g=im.resize((im.width*K,im.height*K)); d=ImageDraw.Draw(g)
    for i,((x,y,w,h),t) in enumerate(zip(*f)):
        c=(10,11,12); fondo,let=(VERDE,(0,0,0)) if i==on else (c,(255,255,255))
        if modo==2:
            s=4;k=9
            pts=[(x+s+k,y),(x+w+s,y),(x+w+s-0,y+h-0-k-8),(x+w-s-8,y+h),(x-s,y+h),(x-s+ (h-14)*.2*0+0,y+k+8)]
            inc=8; pts=[(x+inc/2,y),(x+w+inc/2,y),(x+w-inc/2+3,y+h-12),(x+w-inc/2-10,y+h),(x-inc/2,y+h)]
            pts=[(a*K,b*K) for a,b in pts]; d.polygon(pts,fill=fondo); d.line(pts+pts[:2],fill=VERDE,width=2*K,joint='curve')
        else: d.rounded_rectangle([x*K,y*K,(x+w)*K,(y+h)*K],6*K,fill=fondo,outline=VERDE,width=2*K)
        texto(d,x+w/2-(1 if modo==2 else 0),y+h/2,t,modo>0,let,maximo=w-18)
    return g.resize(im.size,Image.LANCZOS)
def titulo(im,cx,cy,t,cap):
    g=im.resize((im.width*K,im.height*K)); d=ImageDraw.Draw(g); texto(d,cx+1.5,cy+1.5,t,True,(0,0,0),cap); texto(d,cx,cy,t,True,(255,255,255),cap); return g.resize(im.size,Image.LANCZOS)
A1,A2=690,800; H=350; CAB=46
hoja=Image.new('RGB',(A1+A2+60,3*(H+CAB+14)+20),(48,50,56)); d=ImageDraw.Draw(hoja)
rot=ImageFont.truetype(UB,26)
for m,t in enumerate(['AHORA','A: solo cambia la letra de los botones','B: la letra, también en los títulos, y botones inclinados como ella']):
    y=14+m*(H+CAB+14); d.text((20,y+6),t,font=rot,fill=(255,255,255))
    a=botones(p.copy(),F1,m).crop((640-A1//2,300,640+A1//2,300+H))
    b=q.copy()
    if m==2: tapa(b,560,212,722,266); b=titulo(b,640,240,'PAUSED',30)
    b=botones(b,F2,m).crop((640-A2//2,180,640+A2//2,180+H))
    hoja.paste(a,(20,y+CAB)); hoja.paste(b,(40+A1,y+CAB))
hoja.save('propuesta.png'); print(hoja.size)
z=[botones(q.copy(),F3,m).crop((250,270,1030,330)) for m in (0,1,2)]
w=Image.new('RGB',(1560,380)); [w.paste(x.resize((1560,120)),(0,i*126)) for i,x in enumerate(z)]; w.save('zoom.png')
