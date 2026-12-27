# Envia pulsaciones solo a la ventana "Cuadrado"
import sys,time
from ctypes import *
X=CDLL("libX11.so.6"); W=c_ulong
class K(Structure):
    _fields_=[("type",c_int),("serial",c_ulong),("send",c_int),("d",c_void_p),("w",W),("root",W),("sub",W),("time",c_ulong),("x",c_int),("y",c_int),("xr",c_int),("yr",c_int),("state",c_uint),("keycode",c_uint),("same",c_int)]
class E(Union): _fields_=[("k",K),("pad",c_long*24)]
X.XOpenDisplay.restype=c_void_p; d=c_void_p(X.XOpenDisplay(None)); X.XDefaultRootWindow.restype=W
root=X.XDefaultRootWindow(d)
def find(w):
    n=c_char_p()
    a,b,c,m=W(),W(),POINTER(W)(),c_uint()
    if X.XQueryTree(d,W(w),byref(a),byref(b),byref(c),byref(m)):
        for i in range(m.value):
            f=find(c[i])
            if f: return f
    if X.XFetchName(d,W(w),byref(n)) and n.value==b"Cuadrado": return w
w=find(root); assert w,"sin ventana"
X.XStringToKeysym.restype=c_ulong
for name in sys.argv[1:]:
    kc=X.XKeysymToKeycode(d,c_ulong(X.XStringToKeysym(name.encode())))
    for t,m in ((2,1),(3,2)):
        e=E(); e.k=K(t,0,1,d,w,root,0,0,1,1,1,1,0,kc,1)
        X.XSendEvent(d,W(w),1,c_long(m),byref(e)); X.XFlush(d); time.sleep(.15)
