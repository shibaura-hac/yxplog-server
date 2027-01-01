interface NavbarProps {
  operator: string;
  onOperatorChange: (val: string) => void;
  isError: boolean;
  isContestMode: boolean;
  onContestModeChange: (val: boolean) => void;
  /** true: 親のflexレイアウトに従う / false: 画面上部に固定 */
  inline?: boolean;
}

export function Navbar({ 
  operator, 
  onOperatorChange, 
  isError, 
  isContestMode, 
  onContestModeChange,
  inline = false,
}: NavbarProps) {
  return (
    <div className={`${inline ? "relative shrink-0" : "fixed top-0"} z-50 w-full`}>
      {isError && (
        <progress
          className="progress progress-error w-full h-1 rounded-none"
          value="100"
          max="100"
        ></progress>
      )}
      <div className="navbar min-h-12 md:min-h-16 py-1 md:py-2 gap-2 bg-base-100 shadow-lg px-2 md:px-4 border-b border-base-300">
        <div className="flex-1 gap-2 md:gap-4">
          {/* <details> なので、JSが動かないページ（settings等）でも開閉できる */}
          <details className="dropdown lg:hidden">
            <summary className="btn btn-ghost btn-square btn-sm list-none" aria-label="メニュー">
              <svg xmlns="http://www.w3.org/2000/svg" fill="none" viewBox="0 0 24 24" strokeWidth={2} stroke="currentColor" className="w-5 h-5">
                <path strokeLinecap="round" strokeLinejoin="round" d="M4 6h16M4 12h16M4 18h16" />
              </svg>
            </summary>
            <ul className="menu dropdown-content mt-2 w-48 rounded-box bg-base-100 border border-base-300 shadow-xl z-50">
              <li><a href="/" className="py-3">Log</a></li>
              <li><a href="/settings" className="py-3">Settings</a></li>
              <li><a href="/contests" className="py-3">Contests</a></li>
              <li><a href="/status" className="py-3">Status</a></li>
            </ul>
          </details>
          <a href="/" className="btn btn-ghost btn-sm md:btn-md px-1 md:px-4 text-lg md:text-xl normal-case">yxplog</a>
          
          <div className="flex items-center gap-2">
            <span className="text-[10px] uppercase font-bold opacity-50 hidden sm:inline">Normal</span>
            <input 
              type="checkbox" 
              className="toggle toggle-primary toggle-sm" 
              checked={isContestMode}
              onChange={(e) => onContestModeChange((e.target as HTMLInputElement).checked)}
            />
            <span className="text-[10px] uppercase font-bold opacity-50 max-[359px]:hidden">Contest</span>
          </div>

          <div className="hidden lg:flex ml-4 gap-2 border-l border-base-300 pl-4">
            <a href="/settings" className="btn btn-ghost btn-sm uppercase text-xs">settings</a>
            <a href="/contests" className="btn btn-ghost btn-sm uppercase text-xs">contests</a>
            <a href="/status" className="btn btn-ghost btn-sm uppercase text-xs">status</a>
          </div>
        </div>
        <div className="flex-none">
          <div className="form-control">
            <input
              type="text"
              placeholder="オペレーター名"
              className="input input-bordered input-sm px-2 md:px-3 text-base md:text-sm w-28 sm:w-32 md:w-48"
              value={operator}
              onInput={(e) => onOperatorChange((e.target as HTMLInputElement).value)}
            />
          </div>
        </div>
      </div>
    </div>
  );
}
