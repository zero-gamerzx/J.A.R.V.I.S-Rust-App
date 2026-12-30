export function matches(content:string,q:string):boolean { if(!q.trim()) return false; return content.toLowerCase().includes(q.toLowerCase()); }
