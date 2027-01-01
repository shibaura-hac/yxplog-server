import { useEffect } from "preact/hooks";

interface QsoFormProps {
  onSubmit: (e: Event) => void;
  showScrollButton: boolean;
  onScrollToBottom: () => void;
  defaultRst: string;
}

export function QsoForm({ onSubmit, showScrollButton, onScrollToBottom, defaultRst }: QsoFormProps) {
  useEffect(() => {
    const rrst = document.querySelector('input[name="rrst"]') as HTMLInputElement;
    const srst = document.querySelector('input[name="srst"]') as HTMLInputElement;
    if (rrst && (!rrst.value || rrst.value === "59" || rrst.value === "599")) rrst.value = defaultRst;
    if (srst && (!srst.value || srst.value === "59" || srst.value === "599")) srst.value = defaultRst;
  }, [defaultRst]);

  return (
    <div className="relative shrink-0 w-full p-2 md:p-4 bg-base-100 border-t border-base-300 z-40 shadow-2xl">
      {showScrollButton && (
        <button
          type="button"
          className="btn btn-primary btn-sm absolute -top-12 left-2 md:left-4 shadow-lg gap-1 animate-bounce"
          onClick={onScrollToBottom}
        >
          <span>↓</span> New QSO!
        </button>
      )}

      <form id="qso_form" onSubmit={onSubmit}>
        {/* 狭い画面: 4列×2段 / md以上: 横1列 */}
        <div className="grid grid-cols-4 md:flex gap-x-2 gap-y-1 md:gap-2 items-end">
          <div className="form-control col-span-2 min-w-0 md:flex-1">
            <label className="label p-0 pl-1 md:px-1 md:py-1"><span className="label-text text-[10px] uppercase opacity-60 font-bold">Callsign</span></label>
            <input 
                type="text" 
                name="call" 
                placeholder="JA1YXP" 
                autoComplete="off"
                autoCorrect="off"
                autoCapitalize="characters"
                spellcheck={false}
                className="input input-bordered h-11 md:h-12 w-full px-3 md:px-4 text-base md:text-sm uppercase font-bold" 
                required 
            />
          </div>
          
          <div className="form-control min-w-0 md:w-24">
            <label className="label p-0 pl-1 md:px-1 md:py-1"><span className="label-text text-[10px] uppercase opacity-60 font-bold">Band</span></label>
            <select name="band" className="select select-bordered h-11 min-h-0 md:h-12 w-full pl-2 pr-6 md:pl-4 md:pr-10 text-base max-[359px]:text-sm md:text-sm">
              {["3.5", "7", "14", "21", "28", "50", "144", "430", "1200", "2400"].map(b => (
                <option key={b} value={b}>{b}</option>
              ))}
            </select>
          </div>

          <div className="form-control min-w-0 md:w-24">
            <label className="label p-0 pl-1 md:px-1 md:py-1"><span className="label-text text-[10px] uppercase opacity-60 font-bold">Mode</span></label>
            <select name="mode" className="select select-bordered h-11 min-h-0 md:h-12 w-full pl-2 pr-6 md:pl-4 md:pr-10 text-base max-[359px]:text-sm md:text-sm">
              {["SSB", "AM", "FM", "CW", "RTTY"].map(m => (
                <option key={m} value={m}>{m}</option>
              ))}
            </select>
          </div>

          <div className="form-control min-w-0 md:w-24">
            <label className="label p-0 pl-1 md:px-1 md:py-1"><span className="label-text text-[10px] uppercase opacity-60 font-bold">RST R</span></label>
            <input type="text" name="rrst" placeholder="59" className="input input-bordered h-11 md:h-12 w-full px-3 md:px-4 text-base md:text-sm font-mono" defaultValue={defaultRst} required />
          </div>

          <div className="form-control min-w-0 md:w-24">
            <label className="label p-0 pl-1 md:px-1 md:py-1"><span className="label-text text-[10px] uppercase opacity-60 font-bold">RST S</span></label>
            <input type="text" name="srst" placeholder="59" className="input input-bordered h-11 md:h-12 w-full px-3 md:px-4 text-base md:text-sm font-mono" defaultValue={defaultRst} required />
          </div>

          <div className="form-control min-w-0 md:flex-1">
            <label className="label p-0 pl-1 md:px-1 md:py-1"><span className="label-text text-[10px] uppercase opacity-60 font-bold">Memo</span></label>
            <input name="memo" type="text" placeholder="..." autoComplete="off" className="input input-bordered h-11 md:h-12 w-full px-3 md:px-4 text-base md:text-sm" />
          </div>

          <div className="form-control">
            <button type="submit" className="btn btn-primary h-11 min-h-0 md:h-12 w-full md:w-auto px-0 md:px-8">
              Submit
            </button>
          </div>
        </div>
      </form>
    </div>
  );
}
