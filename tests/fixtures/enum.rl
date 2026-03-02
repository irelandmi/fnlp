en Shp{Cir(flt);Rct(flt,flt)}
fn are(s:Shp)->flt{mt s{Shp::Cir(r)=>3.14*r*r;Shp::Rct(w,h)=>w*h}}
fn main(){pr(are(Shp::Cir(5.0)));pr(are(Shp::Rct(3.0,4.0)))}
