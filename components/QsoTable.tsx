import { QSO } from "../islands/LogApp.tsx";

interface QsoTableProps {
  logs: (QSO & { flag?: string })[];
  isContestMode: boolean;
  onCallsignClick: (call: string) => void;
}

export function QsoTable({ logs, isContestMode, onCallsignClick }: QsoTableProps) {
  function idToLocalTime(id: number) {
    const date = new Date(id);
    return date.toLocaleTimeString([], {
      hour: "2-digit",
      minute: "2-digit",
      hour12: false,
      day: "2-digit",
      month: "2-digit",
    }).replace(",", " ");
  }

  return (
    <div className="qso-scroll flex-1 min-h-0 overflow-auto overscroll-contain bg-base-100">
        <table className="table table-zebra table-pin-rows w-full border-collapse max-md:[&_:is(th,td)]:px-1.5 max-md:[&_:is(th,td)]:py-2" id="qso_table">
          <thead>
            <tr className="bg-base-200">
              <th className="text-xs uppercase sticky top-0 bg-base-200 z-20">Time</th>
              <th className="text-xs uppercase sticky top-0 bg-base-200 z-20">Callsign</th>
              <th className="text-xs uppercase sticky top-0 bg-base-200 z-20">Band</th>
              <th className="text-xs uppercase sticky top-0 bg-base-200 z-20 hidden md:table-cell">Mode</th>
              <th className="text-xs uppercase sticky top-0 bg-base-200 z-20">RST<span className="hidden md:inline"> Received</span></th>
              {isContestMode ? (
                  <th className="text-xs uppercase sticky top-0 bg-base-200 z-20 hidden md:table-cell">Operator</th>
              ) : (
                  <th className="text-xs uppercase sticky top-0 bg-base-200 z-20 hidden md:table-cell">RST Sent</th>
              )}
              <th className="text-xs uppercase sticky top-0 bg-base-200 z-20">Memo</th>
            </tr>
          </thead>
          <tbody id="callsign-table-body">
            {logs.map((log) => (
              <tr key={log.id} id={log.id.toString()} className="hover">
                <td className="font-mono text-xs md:whitespace-nowrap">{idToLocalTime(log.id)}</td>
                <td className="font-bold">
                  <div className="flex items-center gap-2">
                    <span className="text-lg leading-none">{log.flag ?? "🏳️"}</span>
                    <span 
                      className="cursor-pointer hover:text-primary hover:underline transition-all"
                      onClick={() => onCallsignClick(log.call)}
                    >
                      {log.call}
                    </span>
                  </div>
                  {isContestMode && (
                    <div className="md:hidden text-xs font-medium opacity-60 truncate max-w-[7rem]">{log.operator || "N/A"}</div>
                  )}
                </td>
                <td>
                  <span className="badge badge-outline badge-sm">{log.band}</span>
                  <div className="md:hidden text-xs mt-1">{log.mode}</div>
                </td>
                <td className="hidden md:table-cell"><span className="badge badge-ghost badge-sm">{log.mode}</span></td>
                <td className="font-mono whitespace-nowrap">
                  {!isContestMode && <span className="md:hidden text-xs opacity-60">R </span>}{log.rrst}
                  {!isContestMode && (
                    <div className="md:hidden"><span className="text-xs opacity-60">S </span>{log.srst}</div>
                  )}
                </td>
                {isContestMode ? (
                    <td className="hidden md:table-cell text-sm font-medium">{log.operator || "N/A"}</td>
                ) : (
                    <td className="hidden md:table-cell font-mono">{log.srst}</td>
                )}
                <td className="text-sm opacity-70 [overflow-wrap:anywhere]">{log.memo}</td>
              </tr>
            ))}
            {logs.length === 0 && (
              <tr>
                <td colSpan={7} className="text-center py-10 opacity-50">
                  No logs found.
                </td>
              </tr>
            )}
          </tbody>
        </table>
    </div>
  );
}
