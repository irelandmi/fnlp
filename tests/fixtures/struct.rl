st Pt{x:flt;y:flt}
im Pt{fn dst(s,o:Pt)->flt{dx=s.x-o.x;dy=s.y-o.y;(dx*dx+dy*dy).sq()}}
fn main(){a=Pt{x:0.0,y:0.0};b=Pt{x:3.0,y:4.0};pr(a.dst(b))}
