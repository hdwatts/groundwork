{
const B=[['First release, for you',[['Test the ground','Four short trials, and the question to Anthropic.'],['Work','Several agents in worktrees, live diffs, editor, terminal, pull requests. From here the app builds itself.'],['Decide and prove','Options side by side, tests that fail first, rules you type. Your team’s repo joins.'],['Compare','Diffs by decision, and two live versions of a screen flipped in place.']]],
['Second release, for your team',[['Share','Signed builds, handing over tickets, reviewing pull requests, Linear and GitHub.'],['Debug','Breakpoints in Ruby, TypeScript and Rust.'],['Away and over time','The phone, and memory that suggests and cleans up.']]],
['Third release, the whole job',[['Everything else','Memory that learns by itself, databases and requests, staged migrations, Go, Java and more.']]]];
document.getElementById('bore').innerHTML=B.map(([r,a])=>`<div class="rl">${r}</div>`+a.map(([n,t])=>`<span class="ly s-decided" aria-hidden="true"></span><div class="in"><b>${n}</b><p>${t}</p></div>`).join('')).join('');
const md=document.getElementById('md').textContent,doc=document.getElementById('doc');
if(window.marked){doc.innerHTML=marked.parse(md);doc.querySelectorAll('table').forEach(x=>{const w=document.createElement('div');w.className='scroll';x.replaceWith(w);w.append(x)})}else{const x=document.createElement('pre');x.textContent=md;doc.replaceChildren(x)}
}
