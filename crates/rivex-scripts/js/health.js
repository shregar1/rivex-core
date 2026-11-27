
const t0=Date.now();
function fmt(ms){const s=Math.floor(ms/1000),m=Math.floor(s/60),h=Math.floor(m/60),d=Math.floor(h/24);if(d>0)return d+"d "+h%24+"h "+m%60+"m";if(h>0)return h+"h "+m%60+"m "+s%60+"s";if(m>0)return m+"m "+s%60+"s";return s+"s"}
document.getElementById("curl-url").textContent=location.origin;
setInterval(()=>{const t=fmt(Date.now()-t0);document.getElementById("uptime").textContent=t;const u2=document.getElementById("uptime2");if(u2)u2.textContent=t},1000);
(()=>{
const dr=document.getElementById("drawer"),ov=document.getElementById("overlay");
document.getElementById("info-btn").onclick=()=>{dr.classList.add("open");ov.classList.add("open")};
document.getElementById("close-btn").onclick=()=>{dr.classList.remove("open");ov.classList.remove("open")};
ov.onclick=()=>{dr.classList.remove("open");ov.classList.remove("open")};
const html=document.documentElement;
const q=window.matchMedia("(prefers-color-scheme:dark)");
if(q.matches)html.classList.add("dark");
document.getElementById("theme-btn").onclick=()=>{html.classList.toggle("dark")};
})();
