//! Trilingual page for ARA 1063 (EN default, PT, ES).
//! Hero: corridor x factor risk matrix (speed, conflicts, darkness,
//! exposure) with heat cells; selecting a row shows prevention actions.
pub const PAGE: &str = r##"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1063 — Urban Mobility Guardian</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#5c1616,transparent),radial-gradient(820px 520px at 112% 112%,#3d0d18,transparent),#120608;color:#ffecec}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(255,107,107,.35);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#ffd7d7;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#ff6b6b,#ff8f5a);color:#2b0606}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px}.sub{color:#e8b8b8;max-width:760px;line-height:1.55}
.stats{display:flex;flex-wrap:wrap;gap:12px;margin-top:18px}
.stat{flex:1 1 180px;background:rgba(255,255,255,.06);border:1px solid rgba(255,107,107,.28);border-radius:22px;padding:16px 20px;backdrop-filter:blur(14px)}
.stat small{color:#ff9d9d;font-weight:800;letter-spacing:.08em;text-transform:uppercase}
.stat b{display:block;font-size:clamp(26px,4vw,40px);margin-top:4px;overflow-wrap:anywhere}
.card{background:rgba(255,255,255,.06);border:1px solid rgba(255,255,255,.13);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.matrixwrap{overflow-x:auto;-webkit-overflow-scrolling:touch}
.matrix{display:grid;grid-template-columns:minmax(170px,1.5fr) repeat(4,minmax(96px,1fr)) minmax(104px,.9fr);gap:8px;min-width:760px}
.cell{border-radius:16px;padding:12px 14px;background:rgba(255,255,255,.05);border:1px solid rgba(255,255,255,.09)}
.head{font-weight:800;color:#ff9d9d;text-transform:uppercase;font-size:13px;letter-spacing:.06em;background:transparent;border:0}
.rowcell{cursor:pointer}
.rowcell.sel{outline:2px solid #ff6b6b;outline-offset:-2px}
.name{font-weight:800;overflow-wrap:anywhere}
.mode{display:inline-block;margin-top:6px;padding:2px 10px;border-radius:999px;background:rgba(255,107,107,.18);border:1px solid rgba(255,107,107,.45);color:#ffc4c4;font-size:13px;font-weight:700}
.heat b{font-size:26px;display:block}
.heat small{color:rgba(255,255,255,.75)}
.heat.red{background:rgba(255,60,60,.32);border-color:#ff6b6b}
.heat.orange{background:rgba(255,143,90,.28);border-color:#ff8f5a}
.heat.amber{background:rgba(255,198,92,.22);border-color:#ffc65c}
.heat.green{background:rgba(61,220,151,.18);border-color:#3ddc97}
.scorecell b{font-size:30px;color:#ff6b6b;display:block}
.detail{display:flex;flex-wrap:wrap;gap:18px;align-items:flex-start}
.big{font-size:clamp(52px,8vw,84px);font-weight:900;color:#ff6b6b;line-height:1}
.detail ul{margin:6px 0;padding-left:20px;line-height:1.7}
.raw{color:#e8b8b8;line-height:1.7;overflow-wrap:anywhere}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(255,255,255,.2);background:#170709;color:#ffecec;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#ff6b6b,#ff8f5a);color:#2b0606;cursor:pointer;margin-top:12px}
.note{color:#d99f9f;font-size:14px;line-height:1.55;margin-top:16px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1063</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="stats">
<div class="stat"><small data-i18n="mean"></small><b id="mean">–</b></div>
<div class="stat"><small data-i18n="criticalcount"></small><b id="crit">–</b></div>
<div class="stat"><small data-i18n="worst"></small><b id="worst">–</b></div>
</section>
<section class="card"><h2 data-i18n="matrix"></h2>
<div class="matrixwrap"><div class="matrix" id="matrix"></div></div></section>
<section class="card"><h2><span data-i18n="plan"></span> — <span id="selname">–</span></h2>
<div class="detail"><div><div class="big" id="bigscore">–</div><div id="biglevel"></div></div>
<div style="flex:1 1 260px"><p class="raw" id="raw"></p><ul id="actions"></ul></div></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Urban Mobility Guardian",subtitle:"A street-level guard post for prevention: risk per corridor and mode from speed, conflicts, lighting and pedestrian exposure — with prevention actions, private and offline.",matrix:"Risk matrix by corridor and mode",plan:"Prevention plan",ranking:"Priority ranking",try:"Assess your corridors",tryhint:"Paste JSON like the example ({\"corridors\":[...]}) with speed_kmh, conflicts_per_day, lighting_pct and pedestrians_per_hour, then assess locally.",analyze:"Assess",limits:"Honest limits: a local prevention organizer based on data you provide, with transparent weights (speed 35%, conflicts 30%, darkness 20%, exposure 15%). It does not replace official traffic authorities or civil defense; in an emergency follow official guidance.",corridor:"Corridor",mode:"Mode",speed:"Speed",conflicts:"Conflicts",darkness:"Darkness",exposure:"Exposure",lighting:"lighting",pedestrians:"pedestrians/h",score:"Risk score",mean:"Mean score",criticalcount:"Critical corridors",worst:"Worst corridor",low:"low",moderate:"moderate",high:"high",critical:"critical",car:"car",bus:"bus",mixed:"mixed",cycling:"cycling",pedestrian:"pedestrian",reduce_speed:"Reduce speed limit and enforce it",signal_timing:"Retune signal timing for safe crossings",traffic_calming:"Add traffic calming (raised crossings, narrower lanes)",protected_crossing:"Build a protected crossing",separate_modes:"Separate conflicting modes in space or time",improve_lighting:"Improve street lighting",reflective_signage:"Add reflective signage and markings",night_audit:"Run a night safety audit",widen_sidewalk:"Widen and clear the sidewalk",pedestrian_refuge:"Add a pedestrian refuge island",ok:"Assessment updated.",err:"Invalid JSON or values."},
pt:{title:"Guardião de Mobilidade Urbana",subtitle:"Posto de guarda em nível de rua para prevenção: risco por corredor e modo a partir de velocidade, conflitos, iluminação e exposição de pedestres — com ações de prevenção, privado e offline.",matrix:"Matriz de risco por corredor e modo",plan:"Plano de prevenção",ranking:"Ranking de prioridade",try:"Avalie seus corredores",tryhint:"Cole JSON como o exemplo ({\"corridors\":[...]}) com speed_kmh, conflicts_per_day, lighting_pct e pedestrians_per_hour e avalie localmente.",analyze:"Avaliar",limits:"Limites honestos: organizador local de prevenção a partir de dados que você fornece, com pesos transparentes (velocidade 35%, conflitos 30%, escuridão 20%, exposição 15%). Não substitui órgãos oficiais de trânsito nem a defesa civil; em emergência siga as orientações oficiais.",corridor:"Corredor",mode:"Modo",speed:"Velocidade",conflicts:"Conflitos",darkness:"Escuridão",exposure:"Exposição",lighting:"iluminação",pedestrians:"pedestres/h",score:"Score de risco",mean:"Score médio",criticalcount:"Corredores críticos",worst:"Pior corredor",low:"baixo",moderate:"moderado",high:"alto",critical:"crítico",car:"carro",bus:"ônibus",mixed:"misto",cycling:"bicicleta",pedestrian:"pedestre",reduce_speed:"Reduzir o limite de velocidade e fiscalizar",signal_timing:"Reajustar tempos semafóricos para travessias seguras",traffic_calming:"Adotar moderação de tráfego (travessias elevadas, faixas mais estreitas)",protected_crossing:"Construir travessia protegida",separate_modes:"Separar modos em conflito no espaço ou no tempo",improve_lighting:"Melhorar a iluminação pública",reflective_signage:"Adicionar sinalização e marcas refletivas",night_audit:"Fazer auditoria de segurança noturna",widen_sidewalk:"Alargar e desobstruir a calçada",pedestrian_refuge:"Adicionar refúgio para pedestres",ok:"Avaliação atualizada.",err:"JSON ou valores inválidos."},
es:{title:"Guardián de Movilidad Urbana",subtitle:"Puesto de guardia a nivel de calle para la prevención: riesgo por corredor y modo según velocidad, conflictos, iluminación y exposición peatonal — con acciones de prevención, privado y sin conexión.",matrix:"Matriz de riesgo por corredor y modo",plan:"Plan de prevención",ranking:"Ranking de prioridad",try:"Evalúa tus corredores",tryhint:"Pega JSON como el ejemplo ({\"corridors\":[...]}) con speed_kmh, conflicts_per_day, lighting_pct y pedestrians_per_hour y evalúa localmente.",analyze:"Evaluar",limits:"Límites honestos: organizador local de prevención a partir de datos que aportas, con pesos transparentes (velocidad 35%, conflictos 30%, oscuridad 20%, exposición 15%). No sustituye a los organismos oficiales de tránsito ni a defensa civil; en una emergencia sigue las indicaciones oficiales.",corridor:"Corredor",mode:"Modo",speed:"Velocidad",conflicts:"Conflictos",darkness:"Oscuridad",exposure:"Exposición",lighting:"iluminación",pedestrians:"peatones/h",score:"Puntaje de riesgo",mean:"Puntaje medio",criticalcount:"Corredores críticos",worst:"Peor corredor",low:"bajo",moderate:"moderado",high:"alto",critical:"crítico",car:"coche",bus:"autobús",mixed:"mixto",cycling:"bicicleta",pedestrian:"peatón",reduce_speed:"Reducir el límite de velocidad y fiscalizarlo",signal_timing:"Reajustar tiempos semafóricos para cruces seguros",traffic_calming:"Aplicar calmado de tráfico (cruces elevados, carriles más estrechos)",protected_crossing:"Construir un cruce protegido",separate_modes:"Separar modos en conflicto en espacio o tiempo",improve_lighting:"Mejorar el alumbrado público",reflective_signage:"Añadir señalización y marcas reflectivas",night_audit:"Hacer una auditoría de seguridad nocturna",widen_sidewalk:"Ensanchar y despejar la acera",pedestrian_refuge:"Añadir una isla de refugio peatonal",ok:"Evaluación actualizada.",err:"JSON o valores no válidos."}};
let lang=localStorage.getItem("ara1063-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function esc(s){return String(s).replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));}
function heat(v){return v>=75?"red":v>=50?"orange":v>=30?"amber":"green";}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("mean").textContent=data.mean_score.toFixed(2);
 document.getElementById("crit").textContent=data.critical+" / "+data.count;
 document.getElementById("worst").textContent=data.worst;
 const cols=[["speed","speed_score","speed_kmh"," km/h"],["conflicts","conflicts_score","conflicts_per_day","/day"],["darkness","darkness_score","lighting_pct","%"],["exposure","exposure_score","pedestrians_per_hour","/h"]];
 let h='<div class="cell head">'+t.corridor+" · "+t.mode+"</div>"+cols.map(c=>'<div class="cell head">'+t[c[0]]+"</div>").join("")+'<div class="cell head">'+t.score+"</div>";
 data.ranking.forEach((r,i)=>{
  h+='<div class="cell rowcell'+(i===sel?" sel":"")+'" data-i="'+i+'"><span class="name">'+esc(r.name)+'</span><br><span class="mode">'+esc(t[r.mode]||r.mode)+"</span></div>";
  cols.forEach(c=>{const v=r[c[1]];
   h+='<div class="cell heat rowcell '+heat(v)+(i===sel?" sel":"")+'" data-i="'+i+'"><b>'+v.toFixed(0)+"</b><small>"+r[c[2]]+c[3]+"</small></div>";});
  h+='<div class="cell scorecell rowcell'+(i===sel?" sel":"")+'" data-i="'+i+'"><b>'+r.score.toFixed(1)+"</b><small>"+t[r.level]+"</small></div>";});
 document.getElementById("matrix").innerHTML=h;
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 const a=data.ranking[sel];
 document.getElementById("selname").textContent=a.name;
 document.getElementById("bigscore").textContent=a.score.toFixed(1);
 document.getElementById("biglevel").textContent=t[a.level]+" · "+t[a.dominant];
 document.getElementById("raw").textContent=a.speed_kmh+" km/h · "+a.conflicts_per_day+" "+t.conflicts.toLowerCase()+"/day · "+t.lighting+" "+a.lighting_pct+"% · "+a.pedestrians_per_hour+" "+t.pedestrians;
 document.getElementById("actions").innerHTML=a.actions.map(x=>"<li>"+t[x]+"</li>").join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1063-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/assess",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({"corridors":[{"name":"North Arterial","mode":"car","speed_kmh":78,"conflicts_per_day":16,"lighting_pct":35,"pedestrians_per_hour":900}]},null,2);
apply();
</script></body></html>
"##;
