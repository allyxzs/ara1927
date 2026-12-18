//! Local-only HTTP server on 127.0.0.1, std TcpListener, one thread per request.
use crate::json::{self, obj, s, Value};
use crate::nucleo::{build, demo_result};
use std::io::{Read, Write};
use std::net::TcpListener;

pub const PORT: u16 = 19270;
pub const ENDPOINT: &str = "/api/build";
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1927 — Mocktail and Juice Builder</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 10% -10%,#facc1533,transparent),radial-gradient(820px 520px at 112% 112%,#a3e6352b,transparent),#080a10;color:#f2f5f9}
.wrap{max-width:1160px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.brand{font-weight:800;letter-spacing:.14em;color:#facc15}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.16);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#dbe7f3;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#facc15,#a3e635);color:#0a0e16}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;line-height:1.08}.sub{color:#a9bccd;max-width:780px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.14);border-radius:26px;padding:22px;backdrop-filter:blur(14px);box-shadow:0 24px 60px rgba(0,0,0,.35);min-width:0;margin-top:18px}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(150px,1fr));gap:14px;margin-top:18px}
.kpi{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.12);border-radius:20px;padding:16px;min-width:0}
.kpi b{font-size:32px;display:block;overflow-wrap:anywhere;color:#facc15}.kpi span{color:#a9bccd;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.hero-title{font-size:13px;text-transform:uppercase;letter-spacing:.12em;color:#a9bccd;margin-bottom:12px}
.verdict{font-size:clamp(20px,3vw,28px);font-weight:800;line-height:1.3}
.row{display:flex;flex-wrap:wrap;gap:10px;align-items:center;justify-content:space-between;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:6px solid #facc15}
.row small{color:#a9bccd;display:block}
textarea{width:100%;min-height:170px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#050a12;color:#eef4fb;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#facc15,#a3e635);color:#0a0e16;cursor:pointer;margin-top:12px}
.note{color:#93a7ba;font-size:14px;line-height:1.55;margin-top:18px}
.hero{display:flex;flex-wrap:wrap;gap:14px;justify-content:center;align-items:flex-end;min-height:190px}
.unit{position:relative;flex:1 1 90px;max-width:140px;height:180px;border:2px solid rgba(255,255,255,.35);border-radius:18px 18px 34px 34px;overflow:hidden;background:rgba(255,255,255,.05)}
.unit:before{content:"";position:absolute;top:10px;right:12px;width:34px;height:34px;border-radius:50%;border:5px solid #facc15;background:radial-gradient(circle,#fef9c3 0 30%,#facc15 31% 60%,transparent 61%);z-index:2}
.unit .fill{position:absolute;left:0;right:0;bottom:0;background:linear-gradient(180deg,#fde047,#f59e0b)}
.unit span{position:absolute;left:0;right:0;bottom:8px;text-align:center;font-weight:800;color:#10131a}
@media(max-width:640px){.wrap{padding:14px}.card{padding:16px}}
</style></head><body><div class="wrap">
<header><div class="brand">ARA 1927</div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><div class="hero-title" data-i18n="hero"></div><div id="hero" class="hero"></div>
<div class="kpis"><div class="kpi"><b id="k1v">–</b><span data-i18n="k1"></span></div><div class="kpi"><b id="k2v">–</b><span data-i18n="k2"></span></div><div class="kpi"><b id="k3v">–</b><span data-i18n="k3"></span></div></div>
<p class="verdict" id="verdict"></p></section>
<section class="card"><div class="hero-title" data-i18n="items"></div><div id="rows"></div></section>
<section class="card"><div class="hero-title" data-i18n="try"></div><p class="sub" data-i18n="tryhint"></p>
<textarea id="input" spellcheck="false">{
 "sparkling": true,
 "parts": [
  {
   "name": "orange juice",
   "ml": 120
  },
  {
   "name": "pineapple juice",
   "ml": 80
  },
  {
   "name": "lime juice",
   "ml": 20
  },
  {
   "name": "mint syrup",
   "ml": 15
  },
  {
   "name": "sparkling water",
   "ml": 100
  }
 ]
}</textarea>
<button class="btn" id="run" data-i18n="run"></button><p class="note" id="status"></p></section>
<p class="note" data-i18n="limits"></p>
</div><script>
const I18N={"en":{"title":"Mocktail and Juice Builder","subtitle":"Build alcohol-free blends from a small pantry catalog: juices, syrups, herbs and fizz — sugar, acidity and aroma estimated before you press a single citrus.","hero":"Citrus-press glasses · share of the blend","k1":"Balance score","k2":"Sugar (est.)","k3":"Volume","items":"Highlights","try":"Try it with your own JSON","tryhint":"Edit the example and run it locally. Nothing leaves this machine.","run":"Run analysis","ok":"Done — result updated below.","err":"Could not parse that JSON. Check commas and quotes.","result":"Result","score":"Score","limits":"Honest limits: sugar/acid/kcal figures are rough catalog estimates per ingredient, not nutrition labels — fruit ripeness and brands vary. This builder is alcohol-free by design; if you add alcohol elsewhere, that is on you and the usual responsibility rules apply. Mind allergies (e.g. pineapple, mint) for whoever drinks it.","v_balanced":"Bright and balanced — press, pour over ice and serve.","v_sweet":"On the sweet side — more citrus or sparkling water will lift it.","v_tart":"Tart and sharp — a touch of syrup or sweeter juice rounds it.","v_flat":"A little flat — add fizz or an aromatic herb for lift."},"pt":{"title":"Mocktail and Juice Builder","subtitle":"Monte blends sem álcool a partir de um pequeno catálogo de despensa: sucos, xaropes, ervas e gás — açúcar, acidez e aroma estimados antes de espremer o primeiro cítrico.","hero":"Copos da prensa de cítricos · participação no blend","k1":"Pontuação de equilíbrio","k2":"Açúcar (est.)","k3":"Volume","items":"Destaques","try":"Teste com seu próprio JSON","tryhint":"Edite o exemplo e rode localmente. Nada sai desta máquina.","run":"Executar análise","ok":"Pronto — resultado atualizado abaixo.","err":"Não consegui ler esse JSON. Confira vírgulas e aspas.","result":"Resultado","score":"Pontuação","limits":"Limites honestos: açúcar/acidez/kcal são estimativas grosseiras de catálogo por ingrediente, não rótulos nutricionais — maturação da fruta e marcas variam. Este construtor é sem álcool por desenho; se você adicionar álcool por fora, é por sua conta e valem as regras usuais de responsabilidade. Atenção a alergias (ex.: abacaxi, hortelã) de quem for beber.","v_balanced":"Vibrante e equilibrado — esprema, sirva sobre gelo e aproveite.","v_sweet":"Puxando para o doce — mais cítrico ou água com gás levanta o blend.","v_tart":"Ácido e afiado — um toque de xarope ou suco mais doce arredonda.","v_flat":"Um pouco sem graça — adicione gás ou uma erva aromática."},"es":{"title":"Mocktail and Juice Builder","subtitle":"Crea mezclas sin alcohol desde un pequeño catálogo de despensa: jugos, jarabes, hierbas y gas — azúcar, acidez y aroma estimados antes de exprimir el primer cítrico.","hero":"Vasos de la prensa de cítricos · participación en la mezcla","k1":"Puntuación de equilibrio","k2":"Azúcar (est.)","k3":"Volumen","items":"Destacados","try":"Pruébalo con tu propio JSON","tryhint":"Edita el ejemplo y ejecútalo localmente. Nada sale de esta máquina.","run":"Ejecutar análisis","ok":"Listo — resultado actualizado abajo.","err":"No pude leer ese JSON. Revisa comas y comillas.","result":"Resultado","score":"Puntuación","limits":"Límites honestos: azúcar/acidez/kcal son estimaciones aproximadas de catálogo por ingrediente, no etiquetas nutricionales — la madurez de la fruta y las marcas varían. Este constructor es sin alcohol por diseño; si añades alcohol por fuera, es por tu cuenta y valen las reglas habituales de responsabilidad. Atención a alergias (p. ej. piña, menta) de quien lo beba.","v_balanced":"Brillante y equilibrado — exprime, sirve sobre hielo y disfruta.","v_sweet":"Tirando a dulce — más cítrico o agua con gas lo levanta.","v_tart":"Ácido y afilado — un toque de jarabe o jugo más dulce lo redondea.","v_flat":"Un poco plano — añade gas o una hierba aromática."}};
let lang=localStorage.getItem("ara1927-lang")||"en";if(!I18N[lang])lang="en";
let current=null;
function t(k){return I18N[lang][k]||k}
function render(d){current=d;document.getElementById("k1v").textContent=d.kpis[0];document.getElementById("k2v").textContent=d.kpis[1];document.getElementById("k3v").textContent=d.kpis[2];
document.getElementById("verdict").textContent=t("v_"+d.verdict);
const hero=document.getElementById("hero");hero.innerHTML="";
d.items.forEach(function(it,i){const u=document.createElement("div");u.className="unit";u.title=it.label;
const fill=document.createElement("div");fill.className="fill";fill.style.height=Math.max(4,Math.min(100,it.level))+"%";u.appendChild(fill);
const cap=document.createElement("span");cap.textContent=it.value;u.appendChild(cap);
if(it.x!==undefined&&it.x!==null){u.style.left=it.x+"%";u.style.top=it.y+"%"}
hero.appendChild(u)});
const rows=document.getElementById("rows");rows.innerHTML="";
d.items.forEach(function(it){const r=document.createElement("div");r.className="row";
const left=document.createElement("div");left.innerHTML="<b></b><small></small>";left.querySelector("b").textContent=it.label;left.querySelector("small").textContent=it.sub;
const right=document.createElement("b");right.textContent=it.value;r.appendChild(left);r.appendChild(right);rows.appendChild(r)})}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
document.querySelectorAll("[data-i18n]").forEach(function(el){el.textContent=t(el.getAttribute("data-i18n"))});
document.querySelectorAll("[data-lang]").forEach(function(b){b.classList.toggle("on",b.getAttribute("data-lang")===lang)});
if(current)render(current)}
document.querySelectorAll("[data-lang]").forEach(function(b){b.addEventListener("click",function(){lang=b.getAttribute("data-lang");localStorage.setItem("ara1927-lang",lang);apply()})});
document.getElementById("run").addEventListener("click",function(){
let body;try{body=JSON.parse(document.getElementById("input").value)}catch(e){document.getElementById("status").textContent=t("err");return}
fetch("/api/build",{method:"POST",headers:{"content-type":"application/json"},body:JSON.stringify(body)})
.then(function(r){return r.json()}).then(function(d){if(d.error){document.getElementById("status").textContent=t("err");return}
render(d);document.getElementById("status").textContent=t("ok")})
.catch(function(){document.getElementById("status").textContent=t("err")})});
apply();
fetch("/api/demo").then(function(r){return r.json()}).then(render);
</script></body></html>
"#;

fn respond(stream: &mut std::net::TcpStream, status: u16, ctype: &str, body: &str) {
    let reason = match status { 200 => "OK", 400 => "Bad Request", 404 => "Not Found", _ => "Error" };
    let _ = write!(
        stream,
        "HTTP/1.1 {} {}\r\ncontent-type: {}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{}",
        status, reason, ctype, body.len(), body
    );
}

fn handle(mut stream: std::net::TcpStream) {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    let mut header_end = None;
    let mut content_length = 0usize;
    loop {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(k) => {
                buf.extend_from_slice(&chunk[..k]);
                if header_end.is_none() {
                    if let Some(pos) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
                        header_end = Some(pos + 4);
                        let head = String::from_utf8_lossy(&buf[..pos]).to_lowercase();
                        for line in head.lines() {
                            if let Some(v) = line.strip_prefix("content-length:") {
                                content_length = v.trim().parse().unwrap_or(0).min(100_000);
                            }
                        }
                    }
                }
                if let Some(he) = header_end {
                    if buf.len() >= he + content_length {
                        break;
                    }
                }
                if buf.len() > 200_000 {
                    break;
                }
            }
            Err(_) => return,
        }
    }
    let text = String::from_utf8_lossy(&buf).to_string();
    let mut parts = text.splitn(2, "\r\n\r\n");
    let head = parts.next().unwrap_or("");
    let body = parts.next().unwrap_or("");
    let mut line = head.lines().next().unwrap_or("").split_whitespace();
    let method = line.next().unwrap_or("");
    let path = line.next().unwrap_or("/").split('?').next().unwrap_or("/");
    match (method, path) {
        ("GET", "/") => respond(&mut stream, 200, "text/html; charset=utf-8", PAGE),
        ("GET", "/api/health") => {
            let v = obj(vec![("ok", Value::Bool(true)), ("agente", s("ara1927")), ("porta", json::n(PORT as f64))]);
            respond(&mut stream, 200, "application/json", &v.to_json());
        }
        ("GET", "/api/demo") => respond(&mut stream, 200, "application/json", &demo_result().to_json()),
        ("POST", p) if p == ENDPOINT => match json::parse(body).and_then(|v| build(&v)) {
            Ok(v) => respond(&mut stream, 200, "application/json", &v.to_json()),
            Err(e) => {
                let v = obj(vec![("error", s(&e))]);
                respond(&mut stream, 400, "application/json", &v.to_json());
            }
        },
        _ => {
            let v = obj(vec![("error", s("not found"))]);
            respond(&mut stream, 404, "application/json", &v.to_json());
        }
    }
}

pub fn serve(port: u16) -> std::io::Result<()> {
    let listener = TcpListener::bind(("127.0.0.1", port))?;
    println!("ARA 1927 at http://127.0.0.1:{}", port);
    for stream in listener.incoming() {
        if let Ok(s) = stream {
            std::thread::spawn(move || handle(s));
        }
    }
    Ok(())
}
