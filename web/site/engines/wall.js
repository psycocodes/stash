// The ASCII wall under the hero: links of every kind, which turn into the things behind them, which turn into one folder.
// One character per cell, all worked out in a single shader; scrolling moves it from picture to picture.
const cv = document.getElementById("wall"), sec = cv.parentElement;
const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
const gl = cv.getContext("webgl2", { alpha: false, antialias: false });
const RAMP = " .:-=+*coaXO#%@";
const LINKS = "youtube.com/watch?v= instagram.com/reel/ x.com/i/status/ pinterest.com/pin/ reddit.com/r/ tiktok.com/@ soundcloud.com/ tumblr.com/post/ vimeo.com/ bandcamp.com/track/ twitch.tv/clip/ giphy.com/gifs/ youtu.be/ bsky.app/post/ dailymotion.com/video/".split(" ");
const PICS = ["ocean", "forest", "bokeh", "lagoon", "glass", "aurora"];

const VS = "#version 300 es\nvoid main(){vec2 p=vec2(gl_VertexID&1,gl_VertexID>>1)*4.-1.;gl_Position=vec4(p,0.,1.);}";
const FS = `#version 300 es
precision highp float; precision highp sampler2D;
uniform sampler2D uFont,uText,uPics,uFold; uniform vec2 uCell,uGrid,uRes,uTip,uPtr; uniform float uQ,uT,uD,uPush; out vec4 o;
float h(vec2 p){p=fract(p*vec2(123.34,456.21));p+=dot(p,p+45.32);return fract(p.x*p.y);}
float glyph(float c,vec2 f){return texture(uFont,(vec2(mod(c,16.),floor(c/16.))+clamp(f,.02,.98))/vec2(16.,8.)).r;}
float code(vec2 c){vec2 n=vec2(textureSize(uText,0));return floor(texelFetch(uText,ivec2(mod(c,n)),0).r*255.+.5);}
void main(){
  vec2 px=vec2(gl_FragCoord.x,uRes.y-gl_FragCoord.y)/uD;
  /* the arrow and the pointer push the letters aside */
  vec2 a=px-uTip,b=px-uPtr; float ra=length(a*vec2(1.,.62)),rb=length(b);
  px-=normalize(a+.001)*uPush*exp(-ra*ra/9000.)*34.+normalize(b+.001)*exp(-rb*rb/6000.)*18.;
  vec2 c=floor(px/uCell),f=fract(px/uCell),u=(c+.5)/uGrid,m=(c+.5)*uCell-uRes/uD*.5;
  float n=h(c),spread=length(m)/length(uRes/uD*.5);
  /* each cell changes over at its own moment, the middle first */
  float k1=uQ*1.0-(.10+.22*spread+.10*n), k2=uQ-(.56+.20*(1.-spread)+.10*n);
  float row=c.y, dir=m.x<0.?1.:-1., sp=(1.+2.*h(vec2(row,7.)))*(h(vec2(row,3.))<.5?-1.:1.);
  float cT=code(vec2(c.x+floor(uT*sp),row));
  vec3 link=vec3(.93,.92,.90)*(.13+.16*h(vec2(floor((c.x+floor(uT*sp))/9.),row)));
  vec4 pic=texture(uPics,u), fol=texture(uFold,u);
  float lum=dot(pic.rgb,vec3(.3,.59,.11)); lum*=.86+.14*sin(uT*1.4+u.x*9.-u.y*6.);
  float ramp=float(${RAMP.length});
  float ch=cT; vec3 col=link;
  if(k1>0.){ ch=96.+floor(clamp(pow(lum,.8)*1.15,0.,.999)*ramp)*step(.5,pic.a); col=pic.rgb/max(.12,max(pic.r,max(pic.g,pic.b)))*(.34+.66*lum); }
  if(k2>0.){
    float fl=fol.r;
    if(fol.a>.5){ ch=96.+floor(clamp(fl+.05*sin(uT*2.+c.x*.5+c.y*.8),0.,.999)*ramp); col=mix(vec3(.93,.92,.90)*(.3+.75*fl),vec3(.95,.20,.13)*(.55+.6*fl),step(.5,fol.g)); }
    else { /* what is left of the links runs into the folder */ float cx=c.x-dir*floor(uT*(5.+5.*h(vec2(row,1.)))); ch=code(vec2(cx,row)); float near=1.-smoothstep(.1,1.,spread); col=vec3(.93,.92,.90)*.20*near*step(.62,h(vec2(floor(cx/14.),row))); }
  }
  /* the change itself: a flash of any letter, in red */
  float e=max(1.-abs(k1)/.035,1.-abs(k2)/.045);
  if(e>0.){ ch=33.+floor(h(c+floor(uT*14.))*90.); col=mix(col,vec3(.95,.19,.12),e); }
  float lit=uPush*exp(-ra*ra/22000.); col+=(vec3(.93,.92,.9)*.25)*lit*(1.-step(0.,k1));
  float edge=smoothstep(0.,.10,u.y)*smoothstep(1.,.93,u.y);
  o=vec4(vec3(.043,.043,.047)+col*glyph(ch,f)*edge,1.);
}`;

const shader = (type, src) => {
  const s = gl.createShader(type);
  gl.shaderSource(s, src), gl.compileShader(s);
  if (!gl.getShaderParameter(s, gl.COMPILE_STATUS)) throw new Error(gl.getShaderInfoLog(s));
  return s;
};
const sheet = (w, h) => {
  const c = document.createElement("canvas");
  c.width = w, c.height = h;
  return [c, c.getContext("2d")];
};

function start() {
  const pr = gl.createProgram();
  gl.attachShader(pr, shader(gl.VERTEX_SHADER, VS)), gl.attachShader(pr, shader(gl.FRAGMENT_SHADER, FS)), gl.linkProgram(pr);
  if (!gl.getProgramParameter(pr, gl.LINK_STATUS)) throw new Error(gl.getProgramInfoLog(pr));
  gl.useProgram(pr);
  const U = (n) => gl.getUniformLocation(pr, n), u = Object.fromEntries("uCell uGrid uRes uTip uPtr uQ uT uD uPush".split(" ").map((n) => [n, U(n)]));
  const tex = ["uFont", "uText", "uPics", "uFold"].map((n, i) => (gl.uniform1i(U(n), i), gl.createTexture()));
  const put = (i, src, smooth) => {
    gl.activeTexture(gl.TEXTURE0 + i), gl.bindTexture(gl.TEXTURE_2D, tex[i]);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, gl.RGBA, gl.UNSIGNED_BYTE, src);
    for (const p of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, p, smooth ? gl.LINEAR : gl.NEAREST);
    for (const p of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, p, gl.CLAMP_TO_EDGE);
  };
  const pics = PICS.map((n) => {
    const im = new Image();
    im.onload = () => size();
    im.src = `/img/${n}.webp`;
    return im;
  });
  let W, H, D, cw, ch, cols, rows, ptr = [-999, -999];

  function size() {
    W = cv.clientWidth, H = cv.clientHeight, D = Math.min(devicePixelRatio || 1, 2);
    cv.width = W * D, cv.height = H * D;
    cw = W < 760 ? 6 : 8, ch = Math.round(cw * 1.7), cols = Math.ceil(W / cw), rows = Math.ceil(H / ch);
    // the letters: ASCII first, then the dark-to-light ramp from 96 on
    const gw = Math.ceil(cw * D), gh = Math.ceil(ch * D), [fc, f] = sheet(gw * 16, gh * 8);
    f.font = `600 ${gh * .82}px GeistMono, monospace`, f.textAlign = "center", f.textBaseline = "middle", f.fillStyle = "#fff";
    for (let i = 33; i < 128; i++) f.fillText(i < 96 ? String.fromCharCode(i).toLowerCase() : RAMP[i - 96] ?? "", (i % 16 + .5) * gw, ((i >> 4) + .54) * gh);
    put(0, fc, true);
    // rows of links, one character code per pixel
    const text = new Uint8Array(256 * rows * 4);
    for (let y = 0; y < rows; y++) {
      let s = "";
      while (s.length < 256) s += LINKS[Math.random() * LINKS.length | 0] + Math.random().toString(36).slice(2, 9) + "  ";
      for (let x = 0; x < 256; x++) text[(y * 256 + x) * 4] = s[x].toUpperCase().charCodeAt(0);
    }
    gl.activeTexture(gl.TEXTURE1), gl.bindTexture(gl.TEXTURE_2D, tex[1]);
    gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA, 256, rows, 0, gl.RGBA, gl.UNSIGNED_BYTE, text);
    for (const p of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, p, gl.NEAREST);
    // the pictures, one pixel per character
    const [pc, p] = sheet(cols, rows), nx = W < 760 ? 2 : 3, ny = 6 / nx, tw = W / nx, th = H / ny, gap = cw * 2;
    p.scale(1 / cw, 1 / ch);
    pics.forEach((im, i) => {
      if (!im.naturalWidth) return;
      const x = (i % nx) * tw + gap / 2, y = (i / nx | 0) * th + gap / 2, w = tw - gap, h = th - gap, k = Math.max(w / im.width, h / im.height);
      p.save(), p.beginPath(), p.rect(x, y, w, h), p.clip();
      p.drawImage(im, x + (w - im.width * k) / 2, y + (h - im.height * k) / 2, im.width * k, im.height * k), p.restore();
    });
    put(2, pc);
    // the folder: red channel is how light it is, green marks the paper sticking out
    const [oc, g] = sheet(cols, rows), s = Math.min(W * .74, H * .92, 860);
    g.scale(1 / cw, 1 / ch), g.translate(W / 2, H * .56), g.scale(s / 100, s / 100);
    const box = (x, y, w, h, c) => (g.fillStyle = c, g.beginPath(), g.roundRect(x, y, w, h, 3), g.fill());
    box(-46, -36, 34, 20, "#8c0000"), box(-46, -28, 92, 58, "#8c0000");
    for (const [x, y, turn, tone] of [[-36, -40, -.06, "#c0"], [-6, -46, .03, "#ff"], [18, -38, .08, "#a8"]]) {
      g.save(), g.translate(x + 11, y + 20), g.rotate(turn);
      box(-12.5, -21.5, 25, 43, "#000"), box(-11, -20, 22, 40, tone + "ff00"), g.restore();
    }
    const sh = g.createLinearGradient(-46, -16, 30, 34);
    sh.addColorStop(0, "#ff0000"), sh.addColorStop(.5, "#a80000"), sh.addColorStop(1, "#600000");
    box(-49, -17.5, 98, 53, "#000"), box(-47, -15, 94, 48, sh);
    put(3, oc);
    draw(performance.now());
  }

  function draw(now) {
    const r = sec.getBoundingClientRect(), run = r.height - H, tip = window.stashTip, up = cv.getBoundingClientRect().top;
    // starts while it is still coming up the screen, ends a little before it leaves
    const q = still ? 1 : Math.min(1, Math.max(0, (H * .35 - r.top) / (run + H * .15)));
    gl.viewport(0, 0, cv.width, cv.height);
    gl.uniform2f(u.uCell, cw, ch), gl.uniform2f(u.uGrid, cols, rows), gl.uniform2f(u.uRes, cv.width, cv.height), gl.uniform1f(u.uD, D);
    gl.uniform2f(u.uTip, tip ? tip[0] : -999, tip ? tip[1] - up : -999), gl.uniform2f(u.uPtr, ptr[0], ptr[1] - up);
    gl.uniform1f(u.uPush, tip && window.stashLift ? Math.min(1, tip[2] / 26) : 0), gl.uniform1f(u.uQ, q), gl.uniform1f(u.uT, still ? 0 : now / 1000 % 3600);
    gl.drawArrays(gl.TRIANGLES, 0, 3);
  }
  let on = false;
  const frame = (now) => on && (draw(now), requestAnimationFrame(frame));
  size();
  document.fonts.load("600 16px GeistMono").then(size, () => {});
  addEventListener("resize", size);
  if (still) return;
  addEventListener("pointermove", (e) => e.pointerType === "mouse" && (ptr = [e.clientX, e.clientY]), { passive: true });
  window.STASH.whenVisible(sec, () => on || (on = true, requestAnimationFrame(frame)), () => (on = false));
}
try {
  start();
} catch (e) {
  // no WebGL: the section falls back to its words
  document.documentElement.classList.add("nowall");
  console.warn(e);
}
