export function matchesDoc(title:string,summary:string,content:string,q:string):boolean {return title.toLowerCase().includes(q.toLowerCase())||summary.toLowerCase().includes(q.toLowerCase())||content.toLowerCase().includes(q.toLowerCase())}
export function chars(text:string):number{return text.length}
export function words(text:string):number{return text.trim().split(/\s+/).filter(Boolean).length}
