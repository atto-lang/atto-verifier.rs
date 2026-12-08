// Independent bounded reference model; no compiler or Rust implementation is executed.
// For inclusive intervals, monotonicity of mathematical addition gives min=a+c and max=b+d; the sum is contained iff both endpoints are contained. This is not a machine-integer lowering proof.
// Run: node formal/interval-oracle.mjs
// Scope: all nonempty intervals over [-3,3], with deliberately defective controls.
function affineAudit(){
 const intervals=[];for(let a=-3;a<=3;a++)for(let b=a;b<=3;b++)intervals.push([BigInt(a),BigInt(b)]);
 let checked=0,lowerMutant=0,upperMutant=0;
 function extrema(a,b,c,d,e,f){return e<=a+c&&b+d<=f}
 for(const [a,b] of intervals)for(const [c,d] of intervals)for(const [e,f] of intervals){
 let oracle=true;
 for(let x=a;x<=b;x++)for(let y=c;y<=d;y++)if(x+y<e||x+y>f)oracle=false;
 const actual=extrema(a,b,c,d,e,f);
 if(actual!==oracle)throw Error("affine mismatch");
 if((a+c>=e&&a+c<=f)!==oracle)lowerMutant++;
 if((b+d>=e&&b+d<=f)!==oracle)upperMutant++;
 checked++;
 }
 const lo=-(1n<<63n),hi=(1n<<63n)-1n;
 if(extrema(lo,lo,-1n,-1n,lo,hi)||extrema(hi,hi,1n,1n,lo,hi)||!extrema(lo,hi,0n,0n,lo,hi))throw Error("signed extrema");
 if(!lowerMutant||!upperMutant)throw Error("negative controls survived");
 return {checked,lowerMutant,upperMutant,extremeControls:3}
}
console.log(JSON.stringify(affineAudit()));
