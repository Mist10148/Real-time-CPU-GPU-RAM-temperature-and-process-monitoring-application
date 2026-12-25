import { expect, test } from 'vitest'
import { nearest, paths, peakIndex, type Bucket } from './timeline'

function row(start_ms:number, cpu:number, memory:number):Bucket {
  return {start_ms,end_ms:start_ms+1000,resolution_ms:0,gap:null,quality:['ok','ok'],
    metrics:[cpu,memory].map(peak=>({mean:peak,min:peak,peak,peak_ms:start_ms,valid_ms:1000,leaders:[]}))}
}

test('jump follows the selected resource and picks the first tied peak', () => {
  const rows=[row(0,95,40),row(1000,95,88),row(2000,22,40)]
  expect(peakIndex(rows,0)).toBe(0)
  expect(peakIndex(rows,1)).toBe(1)
  expect(peakIndex(rows,2)).toBe(-1)
})

test('cursor snaps to a real interval and paths stop at gaps', () => {
  const buckets=[row(0,95,40),row(1000,22,88),row(4000,33,40)]
  expect(nearest(buckets,1000)).toBe(1)
  expect(nearest(buckets,3000)).toBe(2)
  const d=paths({buckets,from_ms:0,to_ms:5000,coverage:[],gaps:[],incidents:[],last_commit_ms:null},0)
  expect(d.match(/M/g)).toHaveLength(2)
})
