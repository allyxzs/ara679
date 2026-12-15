//! Interface-objeto: livro de auditoria contábil aberto sobre mesa de
//! madeira escura — páginas pautadas creme, lançamentos em tinta,
//! óculos redondos e caneta tinteiro sobre a página, selo de cera
//! "íntegro" ou carimbo vermelho "adulterado".

pub const PAGINA: &str = r##"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 679 — Auditor de Automações</title>
<style>
*{box-sizing:border-box}
body{margin:0;min-height:100vh;color:#24304d;
font-family:Georgia,'Times New Roman',serif;
background:repeating-linear-gradient(90deg,#3d2817 0 118px,#46301c 118px 122px,#38240f 122px 240px)}
header{text-align:center;padding:22px 10px 4px}
.placa{display:inline-block;background:linear-gradient(#c9a45c,#a37f3a);color:#2e2110;
border:2px solid #6e521f;border-radius:6px;padding:10px 30px;
box-shadow:0 4px 10px #000a,inset 0 1px 0 #ffe9b0}
.placa h1{margin:0;font-size:30px;letter-spacing:1px}
.placa p{margin:2px 0 0;font-style:italic;font-size:14px}
.livro{position:relative;max-width:1180px;margin:26px auto 40px;display:flex;
background:#5d3b18;border-radius:10px;padding:14px;
box-shadow:0 24px 44px #000c,0 4px 10px #000a}
.pagina{position:relative;flex:1;padding:26px 28px 90px 44px;min-height:560px;
background:repeating-linear-gradient(#f7efdb 0 31px,#b9c4d6 31px 32px)}
.pagina.esquerda{border-radius:6px 0 0 6px;flex:.82;
box-shadow:inset -28px 0 34px -18px #8a6f4522}
.pagina.direita{border-radius:0 6px 6px 0;flex:1.35;
box-shadow:inset 28px 0 34px -18px #8a6f4522}
.margem{position:absolute;top:0;bottom:0;left:30px;width:2px;background:#c46a5e;opacity:.75}
.lombada{width:10px;background:linear-gradient(90deg,#d8c9a3,#a68d5f,#d8c9a3)}
h2{margin:0 0 4px;font-size:21px;border-bottom:3px double #24304d;padding-bottom:6px}
.sub{font-style:italic;color:#6a5a44;margin:6px 0 14px;font-size:14px}
table{width:100%;border-collapse:collapse;font-size:13.5px}
th{text-align:left;font-variant:small-caps;letter-spacing:.5px;color:#5a4632;
border-bottom:2px solid #24304d;padding:4px 6px 4px 0}
td{padding:7px 6px 7px 0;border-bottom:1px solid #b9c4d655;vertical-align:top}
td.hash{font-family:'Courier New',monospace;font-size:11.5px;color:#5a4632}
tr.quebrado td{background:#9e2b2518;color:#7c1d18;font-weight:bold}
.resultado-ok{color:#2e6b34}.resultado-alerta{color:#9e2b25;font-weight:bold}
.selo{position:absolute;right:34px;bottom:26px;width:118px;height:118px;
display:flex;flex-direction:column;align-items:center;justify-content:center;
text-align:center;transform:rotate(-8deg)}
.selo.integro{background:radial-gradient(circle at 38% 34%,#c0443a,#9e2b25 62%,#7c1d18);
color:#f8e8d8;border-radius:48% 52% 50% 50%/52% 48% 52% 48%;
box-shadow:0 5px 12px #0007,inset 0 0 0 3px #f3d9c866}
.selo.integro b{font-size:17px;letter-spacing:1px}
.selo.integro span{font-size:11px;font-style:italic}
.selo.adulterado{width:auto;height:auto;border:4px double #9e2b25;color:#9e2b25;
padding:10px 16px;border-radius:4px;transform:rotate(-12deg);background:#f7efdb88}
.selo.adulterado b{font-size:22px;letter-spacing:2px}
.oculos{position:absolute;top:-26px;right:56px;width:210px;filter:drop-shadow(3px 5px 4px #0008)}
.caneta{position:absolute;bottom:6px;right:170px;width:250px;transform:rotate(24deg);
filter:drop-shadow(3px 5px 4px #0008)}
.resumo{font-size:14px;line-height:1.55}
.resumo b{font-variant:small-caps}
.filtros{display:flex;gap:8px;margin:12px 0}
input,textarea{width:100%;font:inherit;font-size:13px;color:#24304d;
background:#fffdf4;border:1px solid #a68d5f;border-radius:4px;padding:7px 9px}
textarea{min-height:118px;font-family:'Courier New',monospace;font-size:11.5px}
button{background:#24304d;color:#f7efdb;border:2px solid #141d31;border-radius:4px;
padding:8px 16px;font:inherit;cursor:pointer;box-shadow:2px 2px 0 #141d31}
button:hover{background:#31436a}
.nota{font-size:12.5px;color:#6a5a44;font-style:italic}
#aviso{font-weight:bold;color:#7c1d18;min-height:20px}
@media(max-width:860px){.livro{flex-direction:column}.lombada{width:auto;height:10px}
.pagina{padding-bottom:130px}.oculos{width:150px}.caneta{right:20px;width:190px}}
</style></head><body>
<header><div class="placa">
<h1>Livro de Auditoria</h1>
<p>ARA 679 · Auditor de Automações — quem fez o quê, quando e por qual regra · 127.0.0.1:6790</p>
</div></header>

<div class="livro">
<svg class="oculos" viewBox="0 0 220 80" aria-hidden="true">
<g fill="rgba(200,220,235,.16)" stroke="#2e2110" stroke-width="5">
<circle cx="52" cy="42" r="34"/><circle cx="168" cy="42" r="34"/></g>
<path d="M86 34 Q110 18 134 34" fill="none" stroke="#2e2110" stroke-width="5"/>
<path d="M18 36 L2 22 M202 36 L218 22" stroke="#2e2110" stroke-width="5"/>
<path d="M34 58 L66 24 M150 58 L182 24" stroke="#ffffff" stroke-width="4" opacity=".35"/>
</svg>

<section class="pagina esquerda"><div class="margem"></div>
<h2>Resumo do período</h2>
<p class="sub" id="periodo">abrindo o livro…</p>
<div class="resumo" id="resumo"></div>
<h2 style="margin-top:26px">Folha avulsa</h2>
<p class="nota">Cole registros em JSONL (quando, quem, acao, alvo, regra,
resultado — com ou sem anterior/hash). O auditor sela a cadeia, confere os
selos informados e lança tudo no livro. Segredos são mascarados (••••);
nada sai desta máquina.</p>
<textarea id="jsonl" aria-label="Registros JSONL"
placeholder='{"quando":"2026-12-15T13:00","quem":"robo-backup","acao":"copiar","alvo":"pasta fotos","regra":"backup-diario","resultado":"ok"}'></textarea>
<p><button id="auditar">Lançar no livro</button></p>
<p id="aviso"></p>
</section>

<div class="lombada"></div>

<section class="pagina direita"><div class="margem"></div>
<h2>Lançamentos</h2>
<p class="sub">cada linha carrega o selo SHA-256 da anterior + conteúdo;
alterar o passado quebra a cadeia no ponto da alteração</p>
<div class="filtros">
<input id="f-quem" placeholder="filtrar por quem…" aria-label="Filtrar por quem">
<input id="f-regra" placeholder="filtrar por regra…" aria-label="Filtrar por regra">
</div>
<table><thead><tr><th>nº</th><th>quando</th><th>quem</th><th>o quê</th>
<th>regra</th><th>resultado</th><th>selo</th></tr></thead>
<tbody id="linhas"></tbody></table>
<div class="selo integro" id="selo"><b>ÍNTEGRO</b><span>conferindo…</span></div>
<svg class="caneta" viewBox="0 0 260 44" aria-hidden="true">
<rect x="70" y="14" width="170" height="17" rx="8" fill="#1d2a47"/>
<rect x="70" y="14" width="170" height="6" rx="3" fill="#31436a"/>
<rect x="228" y="12" width="12" height="21" rx="4" fill="#c9a45c"/>
<path d="M70 14 L22 22 L70 31 Z" fill="#c9a45c"/>
<path d="M22 22 L48 22" stroke="#6e521f" stroke-width="2"/>
<circle cx="40" cy="22" r="3" fill="#24304d"/>
<rect x="150" y="10" width="34" height="5" rx="2" fill="#c9a45c"/>
</svg>
</section>
</div>

<script>
let dados=null;
const esc=s=>String(s).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'}[c]));
function desenhar(){
 const quem=document.getElementById('f-quem').value.toLowerCase();
 const regra=document.getElementById('f-regra').value.toLowerCase();
 const lista=dados.registros.filter(r=>
  r.quem.toLowerCase().includes(quem)&&r.regra.toLowerCase().includes(regra));
 document.getElementById('linhas').innerHTML=lista.map(r=>
  '<tr'+(r.quebrado?' class="quebrado"':'')+'><td>'+r.numero+'</td><td>'+esc(r.quando)+
  '</td><td><b>'+esc(r.quem)+'</b></td><td>'+esc(r.acao)+' · '+esc(r.alvo)+
  '</td><td>'+esc(r.regra)+'</td><td class="'+
  (r.resultado==='ok'?'resultado-ok':'resultado-alerta')+'">'+esc(r.resultado)+
  '</td><td class="hash" title="'+esc(r.hash)+'">#'+esc(r.hash.slice(0,10))+'…</td></tr>'
 ).join('')||'<tr><td colspan="7">Nenhum lançamento com esse filtro.</td></tr>';
}
function mostrar(d){
 dados=d;
 const rel=d.relatorio;
 document.getElementById('periodo').textContent=
  rel.total+' lançamentos · '+rel.periodo.inicio+' a '+rel.periodo.fim;
 const lista=(titulo,itens,chave)=>'<b>'+titulo+':</b> '+
  itens.map(i=>esc(i[chave])+' ('+i.total+')').join(', ')+'<br>';
 document.getElementById('resumo').innerHTML=
  lista('por ator',rel.por_ator,'ator')+lista('por regra',rel.por_regra,'regra')+
  lista('por resultado',rel.por_resultado,'resultado')+
  '<b>integridade:</b> '+esc(rel.integridade)+
  (d.adulteracao_demo?'<br><b>teste de adulteração:</b> cópia com o registro '+
   d.adulteracao_demo.primeiro_quebrado+' alterado foi detectada':'');
 const selo=document.getElementById('selo');
 if(d.integro){selo.className='selo integro';
  selo.innerHTML='<b>ÍNTEGRO</b><span>'+d.total+' selos conferem</span>';}
 else{selo.className='selo adulterado';
  selo.innerHTML='<b>ADULTERADO</b><span>quebrou no registro '+
   d.primeiro_quebrado+'</span>';}
 document.getElementById('aviso').textContent=d.integro?'':d.motivo;
 desenhar();
}
document.getElementById('f-quem').oninput=desenhar;
document.getElementById('f-regra').oninput=desenhar;
fetch('/api/demo').then(r=>r.json()).then(mostrar);
document.getElementById('auditar').onclick=async()=>{
 const r=await fetch('/api/auditar',{method:'POST',
  body:document.getElementById('jsonl').value});
 const d=await r.json();
 if(d.erro){document.getElementById('aviso').textContent='⚠ '+d.erro;return;}
 mostrar(d);
};
</script></body></html>
"##;
