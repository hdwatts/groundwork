{
const $=(s,r=document)=>r.querySelector(s),esc=s=>String(s??'').replace(/[&<>"']/g,c=>'&#'+c.charCodeAt(0)+';');
/* ---- sample work ---- */
const L=(q,dec,built,proof,st,o={})=>({q,dec,built,proof,st,...o});
const T0={
tax:{n:'Post a tax event per invoice line',c:'sky',g:'work',why:'Building',face:'ticket',rows:[
 L('Rounding is per line','Per line, half up','2 files','Test passed','decided'),
 L('One event per line','A new event type','3 files','Test passed','decided'),
 L('Sent once','No duplicates after a retry','2 files','Test passed','decided',{must:1}),
 L('Old consumers keep working','Both events for 30 days','1 file','Billing suite passed','decided',{must:1})],fold:['Settled by the repo 4','Left to Claude 1']},
retry:{n:'Retry failed webhook deliveries',c:'lilac',g:'need',why:'Test failed 3 times',face:'ticket',rows:[
 L('Where retries live','Outbox table','3 files','','built',{why:'The failures page needs to query attempts.'}),
 L('One record','An attempt','2 files','','built'),
 L('Arrives twice','Delivered once','2 files','Test passed','proven',{must:1}),
 L('Give up after','24 hours','1 file','Test fails','failed',{must:1}),
 L('Failures are visible','On the endpoint page','2 files','You said yes','word',{must:1})],fold:['Made without you 1','Settled by the repo 3','Left to Claude 1']},
archive:{n:'Archive several invoices at once',c:'buff',g:'need',why:'2 open',face:'ticket',rows:[
 L('How selection works','','','','open',{open:'design'}),
 L('How long we keep them','','','','open',{open:'keep'}),
 L('Undo','For 10 seconds','','','decided'),
 L('500 at once','Done in under 2 seconds','','','decided',{must:1})],fold:['Settled by the repo 2']},
dunning:{n:'Send dunning emails from the outbox',c:'olive',g:'wait',why:'After Retry failed webhooks',face:'ticket',rows:[
 L('Which invoices','30 days overdue','','','decided'),
 L('Stops when paid','No email after payment','','','decided',{must:1}),
 L('Who it is from','The account owner','','','decided')],fold:['Settled by the repo 5']},
footer:{n:'Correct the VAT line in the PDF footer',c:'stone',g:'ready',why:'All 2 proven',face:'ticket',rows:[
 L('VAT number is shown','For EU customers','1 file','Test passed','proven',{must:1}),
 L('Footer still fits','On one line','1 file','You said yes','word',{must:1})],fold:['Settled by the repo 1']}};
const KEEP={o:['Forever','Seven years','Until you delete them'],pick:1,r:[
 ['In billing',['# no policy found\n3 searches','archive.rb:12\n'],['RETENTION =\n  7.years','ledger/policy.rb:4'],['dependent:\n  :destroy','draft.rb:9']],
 ['For',['No job to build.','Claude, no code'],['Matches the ledger.','Claude, cites policy.rb:4'],['You stay in control.','Claude, no code']],
 ['Against',['The table keeps growing.','Claude, proposed'],['Needs a nightly job.','Claude, proposed'],['Easy to forget.','Claude, no code']]]};
const DIFF={
retry:[['Tests weakened',0,[]],
 ['Give up after','failed',[['app/models/delivery_policy.rb',[[' ',8,'def expired?(delivery)'],['-',9,'  delivery.attempts >= *10*'],['+',9,'  delivery.created_at < *24.hours.ago*'],[' ',10,'end']]]]],
 ['Where retries live','built',[['app/models/webhook_outbox.rb',[[' ',11,'class WebhookOutbox < ApplicationRecord'],['-',12,'  scope :due, -> { where(sent_at: nil) }'],['+',12,'  scope :due, -> { where(sent_at: nil*, failed_at: nil*) }'],['+',13,'  belongs_to :endpoint'],[' ',14,'end']]],['app/jobs/deliver_webhook_job.rb',[['-',4,'  retry_on Net::Timeout, attempts: 5'],['+',4,'  def perform(outbox_id)'],['+',5,'    WebhookOutbox.lock.find(outbox_id).deliver!']]]]],
 ['Made without you','built',[['app/jobs/prune_outbox_job.rb',[['+',3,'  WebhookOutbox.sent.where(sent_at: ..*7.days.ago*).delete_all']]]]]],
tax:[['Rounding is per line','built',[['src/tax/round.ts',[['-',6,'const tax = round(*sum(lines)* * rate)'],['+',6,'const tax = *lines.map*(l => roundHalfUp(l.net * rate))'],[' ',7,'return tax']]]]],
 ['One event per line','built',[['src/events/taxLine.ts',[['+',1,'export type TaxLineEvent = {'],['+',2,'  invoiceId: string; lineId: string; tax: Money'],['+',3,'}']]]]]],
archive:[['How selection works','built',[['src/invoices/InvoiceTable.tsx',[['-',22,'<TableHeader columns={columns} />'],['+',22,'{selected.size > 0'],['+',23,'  ? <SelectionHeader count={selected.size} onArchive={archive} />'],['+',24,'  : <TableHeader columns={columns} />}']]]]]],
dunning:[['Which invoices','built',[['app/queries/overdue.rb',[['+',2,'  Invoice.unpaid.where(due_on: ..30.days.ago)']]]]]],
footer:[['VAT number is shown','proven',[['app/pdf/footer.rb',[['-',14,'  text company.name'],['+',14,'  text [company.name, vat_line].compact.join("  ")']]]]]]};
const CODE={
retry:{f:'webhook_outbox.rb',l:['webhook_outbox.rb','deliver_webhook_job.rb','delivery_policy.rb','webhook_outbox_spec.rb','endpoints_controller.rb'],s:[
 ['class WebhookOutbox < ApplicationRecord',0],['  belongs_to :endpoint','retry'],['  scope :due, -> { where(sent_at: nil, failed_at: nil) }','retry'],['',0],['  def deliver!','retry'],['    return if sent_at','retry'],['    response = endpoint.post(payload)','retry'],['    attempts.create!(error: response.error)','retry'],['    sleep 3 if endpoint.settling?','tax'],['  end','retry'],['end',0]]},
tax:{f:'round.ts',l:['round.ts','taxLine.ts','publish.ts','round.test.ts'],s:[['export function lineTax(lines: Line[], rate: number) {',0],['  // half up, as the ledger does','tax'],['  const tax = lines.map(l => roundHalfUp(l.net * rate))','tax'],['  return tax','tax'],['}',0]]},
archive:{f:'InvoiceTable.tsx',l:['InvoiceTable.tsx','SelectionHeader.tsx','useSelection.ts'],s:[['export function InvoiceTable({ invoices }: Props) {',0],['  const { selected, toggle } = useSelection(invoices)','archive'],['  return <Table>','footer'],['    <TableHeader columns={columns} />',0],['    {invoices.map(i => <Row key={i.id} invoice={i} />)}',0],['  </Table>','footer'],['}',0]]}};
CODE.dunning=CODE.footer=CODE.retry;CODE.checkout={f:'settlement.rb',l:['settlement.rb','invoice.rb','README.md'],s:[['class Settlement',0],['  def run(batch)',0],['    sleep 3 if batch.bank.batching?','tax'],['    batch.post!',0],['  end',0],['end',0]]};
const REASON={retry:['An outbox table, not job retries','You decided this. “The failures page needs to query attempts.”','Arrives twice: test passed'],tax:['Settlement waits 3 seconds','Priti decided this in March. “The bank double-posts if we go faster.”','Settlement suite passed'],archive:['Selection turns the header into a bar','You decided this','No proof yet'],footer:['Table markup is shared with the PDF','Tom decided this in May','Snapshot accepted']};
const PEOPLE=[['Aldgate Press','#ffd6a8','$1,250.00','Jan 12','due'],['Northwind Trading','#bfe3ff','$310.40','Jan 9','paid'],['Søren & Daughters','#d9ccff','$8,900.00','Dec 28','late'],['Ito Ceramics','#c4efd4','$74.25','Jan 15','due'],['Meridian Rail','#ffc9d6','$21,480.00','Jan 3','paid'],['Okafor Legal','#ffe58f','$2,065.00','Dec 19','late'],['Bright & Co','#bdece8','$640.00','Jan 20','due'],['Casa Lumen','#e2d3c0','$1,118.90','Jan 2','paid']];
const STATES=['Typical','500 picked','Some failed','Loading','Empty','Narrow','Dark','Keyboard'],OPTS=['Bar at the bottom','Header becomes the bar','Menu on each row'];
/* ---- state ---- */
const fresh=()=>({t:JSON.parse(JSON.stringify(T0)),panes:[{id:'tax',face:'ticket'}],fo:0,view:'work',o:1,w:0,cmp:50,wm:0,st:0,h:46,uni:0,cm:{},told:{},acc:{},reason:null,phone:null,rules:[['Use an outbox table for anything sent to customers','app/models','3 picks',0],['Give error states a retry button','app/views','2 comments',1],['Never mock the clock, pass time in','billing','You wrote this',0]],say:'',landed:0,rate:0,shape:null});
let S=fresh();const timers={};
const tk=id=>S.t[id],needs=()=>Object.keys(S.t).filter(i=>S.t[i].g==='need');
const crack='<svg viewBox="0 0 44 60" preserveAspectRatio="none" aria-hidden="true"><path d="M-2 34 9 22l7 12 9-17 8 15 5-9 10 8" fill="none" stroke="var(--ink)" stroke-width="15"/><path d="M-2 34 9 22l7 12 9-17 8 15 5-9 10 8" fill="none" stroke="var(--p)" stroke-width="11"/></svg>';
const ly=(r,x='')=>`<span class="ly s-${r.st} ${r.now?'nowl':''} ${r.pk?'pack':''} ${x}">${r.st==='failed'?crack:r.st==='word'?'<em>A</em>':''}</span>`;
const LOG={tax:['Read src/tax/round.ts','Edited src/tax/round.ts, 4 lines','Ran pnpm vitest run src/tax','Edited src/events/taxLine.ts, new file','Edited src/events/publish.ts, 11 lines','Read ledger/consumers.ts','Ran pnpm vitest run src/events','Edited src/events/publish.ts, 3 lines','Ran the billing suite'],archive:['Read src/invoices/InvoiceTable.tsx','Edited SelectionHeader.tsx, new file','Edited InvoiceTable.tsx, 9 lines','Ran pnpm vitest run src/invoices','Edited useSelection.ts, 14 lines','Ran the 500 invoice test','Took a picture of each state'],retry:['Edited delivery_policy_spec.rb, froze the clock','Ran bin/rspec spec/models','Ran the billing suite'],dunning:['Read webhook_outbox.rb','Edited overdue.rb, new file','Edited dunning_job.rb, 18 lines','Ran bin/rspec spec/jobs','Edited dunning_mailer.rb, 6 lines','Ran bin/rspec spec/mailers']};
const words={open:'open',decided:'decided',built:'built',proven:'proven',failed:'failed',word:'your word'};
/* ---- building ---- */
function build(id){const t=tk(id);t.g='work';t.log=t.log||0;t.why='Building';clearInterval(timers[id]);let i=t.rows.findIndex(r=>r.st==='decided'||r.st==='failed'||r.st==='built'&&!r.pf);if(i<0)i=0;
 const step=()=>{const t=tk(id);if(!t||t.g!=='work')return clearInterval(timers[id]);t.rows.forEach(r=>{r.now=0;r.pk=0});
  const r=t.rows.find(r=>r.st==='decided')||t.rows.find(r=>r.st==='failed')||t.rows.find(r=>r.st==='built');
  if(!r){t.g='ready';t.why=`All ${t.rows.length} proven`;clearInterval(timers[id])}
  else{r.st=r.st==='decided'?'built':'proven';r.pk=1;t.log=(t.log||0)+1;if(r.st==='built'){r.built=r.built||'2 files';t.why='Building '+r.q.toLowerCase()}else{r.proof=/fails/.test(r.proof)||!r.proof?'Test passed':r.proof;t.why='Proving '+r.q.toLowerCase()}
   const n=t.rows.find(x=>x.st==='decided')||t.rows.find(x=>x.st==='failed')||t.rows.find(x=>x.st==='built');if(n)n.now=1}
  draw()};
 const f=t.rows.find(r=>r.st==='decided')||t.rows.find(r=>r.st==='failed');if(f)f.now=1;timers[id]=setInterval(step,1500)}
function land(id){clearInterval(timers[id]);const n=tk(id).n;delete S.t[id];S.landed++;S.panes=S.panes.filter(p=>p.id!==id);if(!S.panes.length)S.panes=[{id:Object.keys(S.t)[0]||null,face:'ticket'}];S.fo=0;
 if(id==='retry'){S.rules.unshift(['Encrypt stored payloads','app/models','1 correction',1]);toast('Pull request opened. Learned 1');if(S.t.dunning)build('dunning')}else toast('Pull request opened')}
let tt;function toast(s){S.say=s;clearTimeout(tt);tt=setTimeout(()=>{S.say='';draw()},3200)}
/* ---- rack ---- */
function rack(){const G=[['need','Needs you'],['work','Working'],['ready','Ready'],['wait','Waiting']],n=needs().length;
 $('#next').disabled=!n;$('#next').innerHTML=n?`<span>${n} need${n>1?'':'s'} you</span><span>⌘J</span>`:'<span>Nothing needs you</span>';
 $('#list').innerHTML=G.map(([g,l])=>{const a=Object.entries(S.t).filter(([,t])=>t.g===g);return a.length?`<div class="grp">${l}</div>`+a.map(([id,t])=>`<button class="tk c-${t.c}" data-tk="${id}" aria-current="${S.view==='work'&&S.panes.some(p=>p.id===id)}"><span class="core mini" aria-hidden="true">${t.rows.map(r=>ly({...r,now:0})).join('')}</span><span><b>${esc(t.n)}</b><span class="${g==='need'?'need':''}">${esc(t.why)}</span></span></button>`).join(''):''}).join('');
 document.querySelectorAll('[data-v]').forEach(b=>b.setAttribute('aria-pressed',S.view===b.dataset.v))}
/* ---- faces ---- */
const cta=(id,t)=>t.g==='ready'?`<button class="go" data-do="land">Land</button>`:t.g==='work'?`<button class="go" data-do="stop">Stop</button>`:t.g==='wait'?`<button class="go" data-do="build">Build now</button>`:t.rows.some(r=>r.st==='open')?`<button class="go" data-do="build">Build with ${t.rows.filter(r=>r.st==='open').length} open</button>`:`<button class="go" data-do="build">${t.rows.some(r=>r.st==='failed'||r.st==='built')?'Resume':'Build'}</button>`;
const F={
ticket(id,t,k,p){return `<div class="c-${t.c}">${p?.ask!=null?`<div class="bar" style="border:0;border-bottom:1px solid var(--ink)"><b>Why ${esc(t.rows[p.ask].dec.toLowerCase())}?</b><input type="text" id="whyin" aria-label="Your reason"><button class="ln" data-whyok>Done</button></div>`:''}<div class="colh"><span style="padding:0"><i class="cap" style="display:block"></i></span><span></span><span>Decided</span><span>Built</span><span>Proven</span></div>${t.rows.map((r,i)=>`<button class="row" data-row="${i}" aria-label="${esc(r.q)}, ${words[r.st]}">${ly(r)}<span><b>${esc(r.q)}</b>${r.must?'<br><small>Must hold</small>':''}</span><span>${r.st==='open'?'<b>Open</b>':esc(r.dec)}${r.why?`<br><small>You: ${esc(r.why)}</small>`:''}</span><span class="b3">${r.now&&r.st==='decided'?'Now':['built','proven','failed','word'].includes(r.st)?esc(r.built):''}</span><span class="b4">${r.now&&r.st!=='decided'?'Running':r.st==='failed'?'<b>Test fails</b>':['proven','word'].includes(r.st)?esc(r.proof):r.must?(r.st==='open'?'':'Test ready'):r.st==='open'?'':'<span class="soft">No proof</span>'}</span></button>`).join('')}
 <div class="fold">${t.fold.map(x=>`<span>${esc(x)}</span>`).join('')}</div>${t.log!=null&&LOG[id]?`<div class="log"><b>Activity</b>${LOG[id].slice(0,t.log+1).slice(-6).map((l,i,a)=>`<span class="${i===a.length-1&&t.g==='work'?'':'soft'}">${esc(l)}</span>`).join('')}</div>`:''}${id==='retry'&&t.rows[3]?.st==='failed'?`<div class="act"><div style="flex:1 1 260px"><b>The clock moves during the test</b><br><span class="soft">Claude, cites delivery_policy_spec.rb:18</span></div><button class="ln" data-face="run">Log</button><button class="ln" data-face="code">Fix by hand</button><button class="ln" data-do="build">Resume</button></div>`:''}</div>`},
changes(id,t){const any=t.rows.some(r=>['built','proven','failed','word'].includes(r.st)),d=any?(DIFF[id]||[]).filter(g=>g[1]):[];if(!d.length)return '<div class="fold">No changes yet</div>';
 const mk=s=>esc(s).replace(/\*(.+?)\*(?!\s*r)/g,'<mark>$1</mark>'),ce=(l,k)=>l?`<${l[0]==='+'?`button data-cm="${k}"`:'span'} class="${l[0]==='+'?'a':l[0]==='-'?'m':''}"><i>${l[1]}</i><i>${l[0]==='-'?'−':l[0]}</i><span>${mk(l[2])}</span></${l[0]==='+'?'button':'span'}>`:'<span class="e"></span>';
 return `<div class="c-${t.c} df2"><div class="bar" style="border:0;border-bottom:1px solid var(--ink)"><span style="flex:1">${d.reduce((n,g)=>n+g[2].reduce((m,f)=>m+f[1].filter(l=>l[0]!==' ').length,0),0)} changes, all placed</span><button class="ln" data-uni="0" aria-pressed="${!S.uni}">Side by side</button><button class="ln" data-uni="1" aria-pressed="${!!S.uni}">Unified</button></div>${d.map((g,gi)=>{const K=id+gi,row=t.rows.find(r=>r.q===g[0]);return `<div class="dg"><div class="dgh"><span class="core mini" style="height:28px;width:20px">${ly({st:row?row.st:g[1]})}</span><b>${esc(g[0])}</b><button class="ln" data-acc="${K}" aria-pressed="${!!S.acc[K]}">${S.acc[K]?'Accepted':'Accept'}</button></div>${S.acc[K]?'':g[2].map((f,fi)=>{const rows=[];f[1].forEach((l,i)=>{const k=K+'-'+fi+'-'+i;if(S.uni)rows.push(ce(l,k));else if(l[0]===' ')rows.push(ce(l,k),ce(l,k).replace('class=""','class="dup"'));else if(l[0]==='-')rows.push(ce(l,k),f[1][i+1]?.[0]==='+'?'':ce(null));else rows.push(f[1][i-1]?.[0]==='-'?'':ce(null),ce(l,k))});
  const cms=Object.keys(S.cm).filter(k=>k.startsWith(K+'-'+fi+'-'));return `<div class="fn">${esc(f[0])}</div><div class="dl ${S.uni?'uni':''}">${rows.join('')}</div>${cms.map(k=>S.told[k]?`<div class="cm"><b>You</b><span style="flex:1">${esc(S.cm[k])}</span><span class="soft">Agent told</span></div>`:`<div class="cm"><input type="text" id="cm-${k}" data-cmi="${k}" value="${esc(S.cm[k])}" placeholder="Comment" aria-label="Comment"><button class="go" data-tell="${k}">Tell</button></div>`).join('')}`}).join('')}</div>`}).join('')}</div>`},
code(id,t){const c=CODE[id]||CODE.retry,hl=s=>esc(s).replace(/(&#34;.*?&#34;)/g,'<span class="s">$1</span>').replace(/(\/\/.*)$/,'<span class="q">$1</span>').replace(/\b(class|def|end|return|if|export|function|const|scope)\b(?![^<]*>)/g,'<span class="k">$1</span>').replace(/(^|\s)(:[a-z_]+)/g,'$1<span class="y">$2</span>');
 return `<div class="ed c-${t.c}"><div class="files">${c.l.map(f=>`<span class="${f===c.f?'on':''}">${f}</span>`).join('')}</div><div class="src">${c.s.map(([s,w],i)=>`<button data-why="${id+i}" ${w?'':'disabled'} class="${w?'c-'+(T0[w].c):''}"><u></u><i>${i+11}</i><span>${hl(s)||' '}</span></button>${S.reason===id+i&&w?`<div class="why c-${T0[w].c}"><b>${esc(REASON[w][0])}</b>${esc(REASON[w][1])}<br><span class="soft">${esc(REASON[w][2])}</span></div>`:''}`).join('')}</div></div>`},
run(id,t){const bad=t.rows.find(r=>r.st==='failed');return `<div class="c-${t.c}"><div class="runs">${t.rows.map(r=>`<div><b>${esc(r.q)}</b><span class="soft">${r.must?'In this worktree':'No proof needed'}</span><span>${r.st==='failed'?'<b>Failed</b>':r.st==='proven'?'Passed':r.st==='word'?'You said yes':r.now?'Running':'Not run'}</span></div>`).join('')}</div><div class="term"><span class="d">${esc(id)} $</span> ${id==='tax'||id==='archive'?'pnpm vitest run '+(id==='tax'?'src/tax':'src/invoices'):'bin/rspec spec/models'}\n${bad?`<span class="good">✓ delivers the same event once</span>\n<span class="bad">✗ gives up after 24 hours</span>\n   expected  failed_at to be set\n   got       nil\n   <span class="d">spec/models/delivery_policy_spec.rb:18</span>\n\n2 examples, 1 failure`:t.rows.some(r=>r.st==='proven')?`<span class="good">${t.rows.filter(r=>r.st==='proven').map(r=>'✓ '+esc(r.q.toLowerCase())).join('\n')}</span>`:'<span class="d">Nothing has run yet</span>'}\n<span class="d">${esc(id)} $</span> ▏</div></div>`}};
/* ---- product under design ---- */
function prod(o,st,cls=''){const ld=st===3,em=st===4,many=st===1,fail=st===2,nar=st===5,dk=st===6,kb=st===7,sel=em||ld?0:many?500:3,h=S.h;
 const lab=nar?`${sel} selected`:many?'500 invoices selected':`${sel} invoices selected`,bar=c=>`<div class="${c}">${lab}<u>Archive</u>${nar?'':'<u>Export</u>'}</div>`;
 const isS=i=>!ld&&(many||[0,2,3].includes(i));
 return `<div class="prod ${nar?'nar':''} ${dk?'dk':''} ${ld?'ld':''} ${cls}" aria-hidden="true"><div class="sb"><strong>Fernway</strong><span>Overview</span><span class="on">Invoices</span><span>Customers</span><span>Payouts</span><span>Reports</span></div><div class="mn"><div class="hd"><h3>Invoices</h3>${em?'':'<div class="kp"><b>$35,838.55</b><span>Outstanding</span></div><div class="kp"><b>$10,965.00</b><span>Overdue</span></div>'}</div>${fail?'<div class="no">3 of 500 could not be archived<u>Try again</u></div>':''}
 <div class="tb">${em?'<div class="em"><div><b>No invoices yet</b>They appear here when you send one<br><u>New invoice</u></div></div>':`${o===1&&!ld?bar('hb'):`<div class="r h"><i class="ck ${many&&o!==2?'y':''}"></i><span>Customer</span><span class="dt">Due</span><span class="am">Amount</span><span class="chip" style="padding:0">Status</span><span></span></div>`}${PEOPLE.map((p,i)=>`<div class="r ${isS(i)&&o!==2?'sel':''} ${fail&&[1,4,5].includes(i)?'err':''} ${kb&&i===(o===0?0:2)?'foc':''}" style="height:${h}px"><i class="ck ${isS(i)&&o!==2?'y':''}"></i><span class="cu"><i class="av" style="background:${p[1]};font-style:normal">${p[0].split(/[^\p{L}]+/u).slice(0,2).map(w=>w[0]).join('')}</i>${p[0]}</span><span class="dt">${p[3]}</span><span class="am">${p[2]}</span><span class="chip ${p[4]}">${{due:'Due',paid:'Paid',late:'Overdue'}[p[4]]}</span><span>···</span></div>`).join('')}`}</div>${em||ld?'':o===0?bar('fb'):o===2?'<div class="mu"><span>Archive</span><span>Export</span><span>Duplicate</span></div>':''}</div></div>`}
function stage(){const a=S.w,b=S.o,D=[['Actions','Bottom of the window','In the table header','Inside each row'],['Covers rows','1','None','3'],['Clicks to archive 500','2','2','1,000'],['Focus after picking','Last on the page','Next','Next']],R=S.st===5?'n':'';
 return `<div class="stage"><div class="sthead"><button class="ln" data-close>Back</button><b>How selection works</b>${OPTS.map((o,i)=>`<button class="ln" data-o="${i}" aria-pressed="${i===b}">${i+1} ${o}</button>`).join('')}<button class="go" data-pickd="${b}">Pick ${b+1}</button></div>
 <div class="view ${R}">${prod(b,S.st)}${a===b?'':`<div style="position:absolute;inset:0;clip-path:inset(0 ${S.wm?100-S.cmp:100}% 0 0);background:inherit" id="wipeA">${prod(a,S.st)}</div>${S.wm?`<div class="wl" style="left:${S.cmp}%"></div><span class="tag" id="tA" style="right:calc(${100-S.cmp}% + 9px)">${a+1}</span><span class="tag" id="tB" style="left:calc(${S.cmp}% + 9px)">${b+1}</span><input class="wipe" id="wipe" type="range" min="0" max="100" value="${S.cmp}" aria-label="Compare option ${a+1} with option ${b+1}">`:''}`}</div>
 <div class="diffs"><button class="ln" data-hold>Hold to see ${a+1}</button><button class="ln" data-wm aria-pressed="${!!S.wm}">Wipe</button>${D.filter(d=>d[a+1]!==d[b+1]).map(d=>`<span><b>${d[0]}</b> ${d[a+1]} <span class="soft">to</span> ${d[b+1]}</span>`).join('')}<span class="nud" role="group" aria-label="Row height"><button data-nud="-2" aria-label="Rows shorter">−</button><output>Rows ${S.h} px</output><button data-nud="2" aria-label="Rows taller">+</button></span></div>
 <div class="strip">${STATES.map((s,i)=>`<button data-st="${i}" aria-pressed="${i===S.st}">${s}</button>`).join('')}</div></div>`}
const GEN={o:['Smallest change','Change the cause'],pick:0,r:[['In billing',['# 1 place\n1 search','Claude, no code'],['# 3 places\n1 search','Claude, no code']],['For',['Quick to undo.','Claude, no code'],['Fixes it everywhere.','Claude, no code']],['Against',['May come back.','Claude, no code'],['Touches more files.','Claude, proposed']]]};
function keep(t,K=KEEP,ri=1,say='Claude picks 2, because of the ledger'){return `<div class="opt c-${t.c}"><table><thead><tr><th></th>${K.o.map((o,i)=>`<th><button data-pickk="${i}" data-r="${ri}"><b>${i+1} ${o}</b></button></th>`).join('')}</tr></thead><tbody>${K.r.map((r,j)=>`<tr><th>${r[0]}</th>${r.slice(1).map(c=>`<td>${j?esc(c[0]):`<pre>${esc(c[0])}</pre>`}<small>${esc(c[1])}</small></td>`).join('')}</tr>`).join('')}</tbody></table><div class="bar">${S.shape?`<span style="flex:1">${say}</span>`:'<button class="ln" data-cp>Claude’s pick</button><span style="flex:1"></span>'}<button class="ln" data-close>Back</button></div></div>`}
/* ---- whole view ---- */
function pane(p,i){const t=tk(p.id);if(!t)return '<section class="pane"><div class="fold">Nothing in the rack</div></section>';const od=p.open;
 const body=od==='design'?stage():od==='keep'?keep(t):od==='gen'?keep(t,GEN,0,'Claude can’t choose between these yet'):F[p.face](p.id,t,0,p);
 return `<section class="pane c-${t.c}" data-pane="${i}" aria-label="${esc(t.n)}">${od==='design'?`<i style="display:block;height:6px;background:var(--c);flex:none"></i>`:`<div class="ph"><div><h2 class="wide">${esc(t.n)}</h2><p>${esc(t.why)}</p></div>${S.panes.length>1?`<button class="ln" data-shut aria-label="Close this pane">Close</button>`:'<button class="ln" data-split>Split</button>'}${cta(p.id,t)}</div>`}<div class="body">${body}</div>${od==='design'?'':`<div class="faces">${[['ticket','Ticket'],['code','Code'],['changes','Changes'],['run','Run']].map(([f,l])=>`<button data-face="${f}" aria-pressed="${p.face===f&&!od}">${l}</button>`).join('')}<input class="tell" id="tell${i}" placeholder="Tell the agent" aria-label="Tell the agent"></div>`}</section>`}
function phone(){const a=tk('archive'),r=a?.rows[1],o=S.phone??1;const inn=r?.st==='open'?`<h3 class="wide">How long do we keep archived invoices?</h3>${KEEP.o.map((x,i)=>`<button class="o" data-ph="${i}" aria-pressed="${o===i}"><b>${o===i?'● ':'○ '}${x}</b><span class="soft">${o===i?esc(KEEP.r[1][i+1][0])+' '+esc(KEEP.r[2][i+1][0]):''}</span></button>`).join('')}<button class="go big" data-phpick="${o}">Pick with Face ID</button>`:`<h3 class="wide">Nothing needs you here</h3>${Object.values(S.t).map(t=>`<div class="o c-${t.c}" style="display:grid;grid-template-columns:26px 1fr;gap:12px;align-items:center"><span class="core mini">${t.rows.map(r=>ly({...r,now:0})).join('')}</span><span><b>${esc(t.n)}</b><span class="soft">${esc(t.why)}</span></span></div>`).join('')}`;
 return `<section class="pane"><div class="body"><div class="phw"><div class="phone"><header><span>9:05</span><span>Your Mac, awake</span></header><div class="in">${inn}</div></div><div><h2 class="wide" style="font-size:26px;margin:0 0 14px">From the phone</h2><p>Read, pick, say yes to a picture, and stop.</p><h2 class="wide" style="font-size:18px;margin:22px 0 6px">Only at the Mac</h2><p>Free text, starting builds, permission prompts, landing and settings.</p></div></div></div></section>`}
function memory(){return `<section class="pane"><div class="ph"><div><h2 class="wide">Memory</h2><p>${S.rules.length} rules for billing</p></div></div><div class="body"><div class="mem">${S.rules.map((r,i)=>`<div><input id="ru${i}" data-ru="${i}" value="${esc(r[0])}" aria-label="Rule ${i+1}"><span style="display:flex;gap:8px;flex-wrap:wrap">${r[3]?`<button class="ln" data-keep="${i}">Keep</button>`:'<button class="ln" data-repo>Move to repo</button>'} <button class="ln" data-forget="${i}">Forget</button></span><span class="soft">${esc(r[1])}, ${esc(r[2]).toLowerCase()}${r[3]?', suggested':''}</span></div>`).join('')}</div></div></section>`}
const INB=[['Export invoices as CSV','Linear','Assigned to you'],['Login times out on slow networks','GitHub','Assigned to you'],['Speed up the payouts page','Pull request','Tom asks for your review']];
function fresh2(){return `<section class="pane"><div class="ph"><div><h2 class="wide">New</h2></div></div><div class="body"><div style="padding:18px;display:grid;gap:12px;max-width:760px"><textarea id="newt" rows="4" aria-label="What do you need?" placeholder="Type, paste, drop an image or a Linear link"></textarea><div style="display:flex;gap:10px;flex-wrap:wrap"><button class="go" data-new="look">Look</button><button class="ln" data-new="build">Build</button><button class="ln" data-new="talk">Talk</button></div></div></div></section>`}
function checkout(){return `<section class="pane"><div class="ph"><div><h2 class="wide">Your checkout</h2><p>main, 2 loose changes</p></div><button class="ln" data-new="loose">Make ticket</button></div><div class="body">${F.code('checkout',{c:'sky'})}</div></section>`}
const REC=[['Copy','.env.local, CLAUDE.local.md'],['Clone','node_modules, vendor/bundle'],['Set up','pnpm install --offline, bin/setup --skip-server'],['Services','postgres and redis, one set per ticket'],['Whole app','bin/dev, one at a time'],['Pull request','Preview environment']];
function recipe(){return `<section class="pane"><div class="ph"><div><h2 class="wide">Recipe</h2><p>A worktree is ready in 24 seconds</p></div><button class="go" data-test>Test</button></div><div class="body opt"><table>${REC.map(r=>`<tr><th>${r[0]}</th><td>${r[1]}</td></tr>`).join('')}</table></div></section>`}
function inbox(){return `<section class="pane"><div class="ph"><div><h2 class="wide">Inbox</h2><p>${INB.length} waiting</p></div></div><div class="body"><div class="mem">${INB.map(r=>`<div><b style="font-size:17px">${r[0]}</b><span></span><span class="soft">${r[1]}. ${r[2]}</span></div>`).join('')}</div></div></section>`}
let lastH='';
function draw(){rack();const f=document.activeElement,key=f&&[...f.attributes||[]].find(a=>a.name.startsWith('data-')),pi=f?.closest?.('[data-pane]')?.dataset.pane,fid=f?.id,sc=[...document.querySelectorAll('.pane .body')].map(b=>b.scrollTop),vals={};document.querySelectorAll('#panes input[type=text],#panes textarea').forEach(e=>{if(e.id)vals[e.id]=[e.value,e.selectionStart]});
 const h=S.view==='phone'?phone():S.view==='memory'?memory():S.view==='inbox'?inbox():S.view==='recipe'?recipe():S.view==='new'?fresh2():S.view==='checkout'?checkout():S.panes.map(pane).join('');if(h===lastH&&!S.say)return;lastH=h;
 $('#panes').innerHTML=h+(S.say?`<div class="toast" role="status">${esc(S.say)}</div>`:'');
 document.querySelectorAll('.pane .body').forEach((b,i)=>b.scrollTop=sc[i]||0);for(const k in vals){const e=document.getElementById(k);if(e)e.value=vals[k][0]}
 if(f&&!document.contains(f)){const e=fid?document.getElementById(fid):key&&$(`${pi!=null?`[data-pane="${pi}"] `:''}[${key.name}="${CSS.escape(key.value)}"]`);e?.focus({preventScroll:true});if(fid&&vals[fid]&&e?.setSelectionRange)e.setSelectionRange(vals[fid][1],vals[fid][1])}}
/* ---- actions ---- */
const show=(id,face='ticket',open)=>{S.view='work';const i=S.panes.findIndex(p=>p.id===id);if(i>=0){S.fo=i;S.panes[i]={id,face,open}}else S.panes[Math.min(S.fo,S.panes.length-1)]={id,face,open};draw()};
function next(){const n=needs();if(!n.length)return;const cur=S.panes[S.fo]?.id,id=n[(n.indexOf(cur)+1)%n.length],o=tk(id).rows.find(r=>r.st==='open');show(id,'ticket',o?.open)}
function decide(id,i,dec,why){const t=tk(id),r=t.rows[i];r.st='decided';r.dec=dec;r.why=why||'';r.pk=1;const left=t.rows.filter(r=>r.st==='open').length;t.why=left?`${left} open`:'Ready to build';if(!left)t.g='need'}
$('#app').addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;const x=b.dataset,pe=b.closest('[data-pane]');if(pe)S.fo=+pe.dataset.pane;const p=S.panes[S.fo]||{};
 if(b.id==='next')return next();
 if('tk'in x)return show(x.tk);if(x.v){S.view=S.view===x.v?'work':x.v;draw();return x.v==='new'&&$('#newt')?.focus()}
 if(x.face){p.face=x.face;p.open=null}
 else if('split'in x){const o=Object.keys(S.t).find(i=>i!==p.id&&(i==='retry'||p.id==='retry'));if(o){S.panes.push({id:o,face:'ticket'});S.fo=1}}
 else if('shut'in x){S.panes.splice(S.fo,1);S.fo=0}
 else if(x.row){const r=tk(p.id).rows[x.row];if(r.open)p.open=r.open;else p.face=r.st==='failed'?'run':['decided','open'].includes(r.st)?'ticket':'changes'}
 else if('close'in x)p.open=null
 else if('whyok'in x){tk(p.id).rows[p.ask].why=$('#whyin').value.trim();p.ask=null}
 else if(x.do==='build')build(p.id)
 else if(x.do==='stop'){clearInterval(timers[p.id]);const t=tk(p.id);t.g='need';t.why='Stopped';t.rows.forEach(r=>r.now=0)}
 else if(x.do==='land')land(p.id)
 else if(x.o){if(+x.o!==S.o){S.w=S.o;S.o=+x.o;S.cmp=50}}
 else if('wm'in x)S.wm=!S.wm
 else if(x.st)S.st=+x.st
 else if(x.nud)S.h=Math.max(34,Math.min(60,S.h+ +x.nud))
 else if(x.pickd){decide('archive',0,OPTS[x.pickd]);p.open=null;p.ask=0}
 else if(x.pickk){decide(p.id,+x.r,b.textContent.replace(/^\d /,''));p.open=null;p.ask=+x.r}
 else if('cp'in x)S.shape=1
 else if(x.uni)S.uni=+x.uni
 else if(x.acc)S.acc[x.acc]=!S.acc[x.acc]
 else if(x.cm){if(S.cm[x.cm]==null)S.cm[x.cm]='';draw();return document.getElementById('cm-'+x.cm)?.focus()}
 else if(x.tell){if(!S.cm[x.tell].trim())return;S.told[x.tell]=1}
 else if(x.why)S.reason=S.reason===x.why?null:x.why
 else if(x.ph)S.phone=+x.ph
 else if(x.phpick){decide('archive',1,KEEP.o[x.phpick]);toast('Picked on your phone')}
 else if(x.keep)S.rules[x.keep][3]=0
 else if(x.forget)S.rules.splice(+x.forget,1)
 else if(x.new){const v=x.new==='loose'?'Two loose changes':$('#newt').value.trim();if(!v)return $('#newt').focus();const id='n'+Date.now(),cs=['lilac','buff','sky','olive','stone'],n=Object.keys(S.t).length;S.t[id]={n:v.split('\n')[0].slice(0,60),c:cs[n%5],g:'need',why:x.new==='look'?'1 open':x.new==='talk'?'Your turn':'Ready to build',face:'ticket',fold:[],rows:x.new==='look'?[L('Which approach','','','','open',{open:'gen'}),L('Works as asked','As you wrote it','','','decided',{must:1})]:[L('Works as asked','As you wrote it','','','decided',{must:1})]};show(id);if(x.new==='build')build(id)}
 else if('test'in x)toast('Worktree ready, 1 proof passed');
 else if('repo'in x)toast('Added to the next change');
 draw()});
const wipe=v=>{const A=$('#wipeA');if(!A)return;A.style.clipPath=`inset(0 ${100-v}% 0 0)`;const L=$('.wl');if(L){L.style.left=v+'%';$('#tA').style.right=`calc(${100-v}% + 9px)`;$('#tB').style.left=`calc(${v}% + 9px)`}};
let held=0;const hold=on=>{if(on===held||!$('#wipeA'))return;held=on;wipe(on?100:S.wm?S.cmp:0)};
$('#app').addEventListener('pointerdown',e=>{if(e.target.closest('[data-hold]'))hold(1)});
for(const v of['pointerup','pointercancel'])addEventListener(v,()=>held&&hold(0));
addEventListener('keydown',e=>{const hk=e.target.closest?.('[data-hold]')&&(e.key===' '||e.key==='Enter')||e.altKey&&e.metaKey&&e.key==='ArrowRight';if(hk&&$('#wipeA')){e.preventDefault();hold(1)}});
addEventListener('keyup',()=>held&&hold(0));
$('#app').addEventListener('input',e=>{const x=e.target.dataset;if(e.target.id==='wipe'){S.cmp=+e.target.value;wipe(S.cmp)}else if(x.cmi)S.cm[x.cmi]=e.target.value;else if(x.ru)S.rules[x.ru][0]=e.target.value});
$('#app').addEventListener('keydown',e=>{if(e.key==='Enter'&&e.target.classList.contains('tell')&&e.target.value.trim()){e.target.value='';toast('Agent told');draw()}if(e.key==='Enter'&&e.target.dataset.cmi)$(`[data-tell="${e.target.dataset.cmi}"]`).click()});
addEventListener('keydown',e=>{if((e.metaKey||e.ctrlKey)&&e.key.toLowerCase()==='j'){e.preventDefault();next()}});
const start=d=>{if(d&&d.t)S={...fresh(),...d,say:''};draw();for(const id in S.t)if(S.t[id].g==='work')build(id)};
const hot=window.claude?.hot;hot?.snapshot?.(()=>S);hot?.ready?hot.ready(start):start(hot?.data);
window.GW={S:()=>S,next,show};
}
