export function folder(info:string,kind:string):boolean { return info.startsWith('[DIR]') || kind==='directory' }
export function expanded(prev:string,id:string):string {return prev===id?'':id}
export function leaf(path:string):string {const clean=path.replace(/[\\/]+$/, '');return clean.split(/[\\/]/).filter(Boolean).pop()||clean}
