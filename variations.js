const fs = require('fs')
const raw = require('zlib').gunzipSync(fs.readFileSync('words.gz')).toString()
const ranks = new Map(raw.trimEnd().split('\n').map(l => [l.slice(1), l.charCodeAt(0)-33]))
const data = {swap:[], omit:[], near:[], twice:[], valid:[], repeat:[], moved:[]}
let seed=9
function rand(n){ seed=seed*16807%2147483647; return seed%n }
for (const keys of ['йцукенгшщзхъ/фывапролджэ/ячсмитьбюё','qwertyuiop/asdfghjkl/zxcvbnm']){
  const words=[...ranks].filter(([w,r])=>keys.includes(w[0])&&w.length<=12&&w.length>=4&&r<=52).map(([w])=>w)
  data.valid.push(...words)
  for(let n=0;n<550;n++){
    const w=words[rand(words.length)], i=rand(w.length-1)
    const k=keys.indexOf(w[i]), x=keys[k+1]&&keys[k+1]!='/'?keys[k+1]:keys[k-1]
    const swap=w.slice(0,i)+w[i+1]+w[i]+w.slice(i+2)
    const errors={
      swap,
      omit:w.slice(0,i)+w.slice(i+1),
      near:w.slice(0,i)+x+w.slice(i+1),
      twice:w.length>=7&&i>1&&swap!=w?swap.slice(0,1)+swap.slice(2):w
    }
    for(const [op,t] of Object.entries(errors)){
      if(t!=w&&(!ranks.has(t)||ranks.get(t)>=63))data[op].push(t+':'+w)
    }
  }
}
seed=31786
// Use the original common-word selection for comparable runs across versions.
function uncommon(w){return !ranks.has(w)||ranks.get(w)===81}
for(const alphabet of [/^[а-яё]+$/,/^[a-z]+$/]){
  const list=[...ranks].filter(([w,r])=>r<=55&&alphabet.test(w)&&w.length>=6&&w.length<=13)
  for(let i=0;i<800;i++){
    const [w]=list[rand(list.length)]
    let j=rand(w.length-2)+1
    const d=w.slice(0,j)+w[j]+w.slice(j)
    if(uncommon(d)&&!/(.)\1\1/.test(d))data.repeat.push(d+':'+w)
    j=rand(w.length-2)
    const m=w.slice(0,j)+w.slice(j+1,j+3)+w[j]+w.slice(j+3)
    if(uncommon(m))data.moved.push(m+':'+w)
  }
}
for(const [id,pairs] of Object.entries(data))fs.writeFileSync(id+'.dat',pairs.join('\n'))
