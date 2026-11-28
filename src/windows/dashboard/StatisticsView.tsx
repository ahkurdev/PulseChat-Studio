import { useEffect, useState } from 'react';
import { DownloadSimple } from '@phosphor-icons/react';
import { useStudioStore } from '@/store/studioStore';
import { getCopy } from '@/i18n/translations';
import { exportChatData, fetchStats } from '@/services/tauriBridge';
import { StatsSummary } from '@/types/chat';
import { PLATFORM_META } from '@/components/PlatformIcons';

export function StatisticsView() {
  const settings = useStudioStore((s) => s.settings);
  const msgCount = useStudioStore((s) => s.messages.length);
  const copy = getCopy(settings.language);

  const [windowMins, setWindowMins] = useState(15);
  const [stats, setStats] = useState<StatsSummary>({
    windowMinutes: 15,
    totalMessages: 0,
    mpm: 0,
    uniqueUsers: 0,
    platformCounts: {},
    eventCounts: {},
    totalDiamonds: 0,
    totalBits: 0,
    topUsers: [],
    timeline: [],
  });

  useEffect(() => {
    let active = true;
    fetchStats(windowMins).then((data) => {
      if (active) setStats(data);
    });
    const timer = setInterval(() => {
      fetchStats(windowMins).then((data) => {
        if (active) setStats(data);
      });
    }, 4000);
    return () => {
      active = false;
      clearInterval(timer);
    };
  }, [windowMins, msgCount]);

  const triggerDownload = async (format: 'csv' | 'json') => {
    const content = await exportChatData(format, windowMins);
    const blob = new Blob([content], {
      type: format === 'csv' ? 'text/csv;charset=utf-8' : 'application/json',
    });
    const url = URL.createObjectURL(blob);
    const a = document.createElement('a');
    a.href = url;
    a.download = `pulsechat-session-${windowMins}m.${format}`;
    a.click();
    URL.revokeObjectURL(url);
  };

  const maxPlatform = Math.max(...Object.values(stats.platformCounts), 1);
  const maxTimeline = Math.max(...stats.timeline.map((b) => b.count), 1);

  return (
    <div className="space-y-4 max-w-5xl mx-auto">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <div>
          <h2 className="text-lg font-bold text-white tracking-tight">{copy.statsTitle}</h2>
          <p className="text-xs text-[#8E92A4]">Persistent session telemetry backed by SQLite WAL</p>
        </div>
        <div className="flex items-center gap-2 flex-wrap">
          <div className="flex bg-[#0C0E14] p-1 rounded-full border border-white/[0.06]">
            {[1, 5, 15, 30, 60].map((m) => (
              <button
                key={m}
                type="button"
                onClick={() => setWindowMins(m)}
                className={`px-3 py-1 rounded-full text-xs font-mono font-bold transition-all ${
                  windowMins === m
                    ? 'bg-[#FF6B2C] text-[#070709]'
                    : 'text-[#8E92A4] hover:text-white'
                }`}
              >
                {m}m
              </button>
            ))}
          </div>
          <button
            type="button"
            onClick={() => triggerDownload('csv')}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#151822] hover:bg-[#1E2231] border border-white/10 text-xs font-bold text-white"
          >
            <DownloadSimple size={14} />
            {copy.exportCsv}
          </button>
          <button
            type="button"
            onClick={() => triggerDownload('json')}
            className="inline-flex items-center gap-1.5 px-3 py-1.5 rounded-full bg-[#151822] hover:bg-[#1E2231] border border-white/10 text-xs font-bold text-white"
          >
            <DownloadSimple size={14} />
            {copy.exportJson}
          </button>
        </div>
      </div>

      {/* KPI Strip */}
      <div className="grid grid-cols-2 lg:grid-cols-5 gap-3">
        {[
          [copy.totalMessages, stats.totalMessages.toString()],
          [copy.mpm, stats.mpm.toFixed(1)],
          [copy.uniqueUsers, stats.uniqueUsers.toString()],
          [copy.totalDiamonds, stats.totalDiamonds.toString()],
          [copy.totalBits, stats.totalBits.toString()],
        ].map(([label, val]) => (
          <div key={label} className="bezel-outer">
            <div className="bezel-inner p-4">
              <div className="font-mono text-2xl font-bold text-white tabular-nums">{val}</div>
              <div className="text-[11px] font-semibold text-[#8E92A4] mt-1">{label}</div>
            </div>
          </div>
        ))}
      </div>

      {/* MPM Sparkline */}
      <div className="bezel-outer">
        <div className="bezel-inner p-5">
          <div className="text-xs font-bold text-[#F4F4F6] mb-3">Activity Timeline</div>
          {stats.timeline.length === 0 ? (
            <div className="h-24 flex items-center justify-center text-xs text-[#585E72]">
              No messages in selected time window
            </div>
          ) : (
            <div className="h-28 flex items-end gap-1.5">
              {stats.timeline.map((b) => (
                <div
                  key={b.minuteTs}
                  title={`${new Date(b.minuteTs).toLocaleTimeString()} • ${b.count} msgs`}
                  className="flex-1 rounded-t-md bg-gradient-to-t from-[#FF6B2C]/40 to-[#FF6B2C] transition-all duration-300"
                  style={{ height: `${Math.max(8, (b.count / maxTimeline) * 100)}%` }}
                />
              ))}
            </div>
          )}
        </div>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-4">
        {/* Platform Distribution */}
        <div className="bezel-outer">
          <div className="bezel-inner p-5 space-y-3">
            <h3 className="text-xs font-bold uppercase tracking-wider text-[#9399AD]">
              {copy.platformDist}
            </h3>
            {Object.entries(stats.platformCounts)
              .sort((a, b) => b[1] - a[1])
              .map(([platform, count]) => {
                const color =
                  PLATFORM_META[platform as keyof typeof PLATFORM_META]?.accent || '#FF6B2C';
                return (
                  <div key={platform} className="flex items-center gap-3">
                    <span className="w-16 text-xs font-bold uppercase text-[#E4E7F0]">
                      {platform}
                    </span>
                    <div className="flex-1 h-3 rounded-full bg-[#090A0F] overflow-hidden">
                      <div
                        className="h-full rounded-full transition-all duration-500 ease-spring"
                        style={{
                          width: `${(count / maxPlatform) * 100}%`,
                          background: color,
                        }}
                      />
                    </div>
                    <span className="w-12 text-right font-mono text-xs font-bold text-white tabular-nums">
                      {count}
                    </span>
                  </div>
                );
              })}
            {Object.keys(stats.platformCounts).length === 0 && (
              <p className="text-xs text-[#585E72] italic">Belum ada data pada rentang ini.</p>
            )}
          </div>
        </div>

        {/* Top Chatters */}
        <div className="bezel-outer">
          <div className="bezel-inner p-5 space-y-2">
            <h3 className="text-xs font-bold uppercase tracking-wider text-[#9399AD] mb-3">
              {copy.topChatters}
            </h3>
            {stats.topUsers.map((u, idx) => {
              const color = PLATFORM_META[u.platform]?.accent || '#FF6B2C';
              return (
                <div
                  key={`${u.platform}:${u.username}`}
                  className="flex items-center gap-3 px-3 py-2 rounded-xl bg-[#090A0F] border border-white/[0.04]"
                >
                  <span className="font-mono text-xs font-bold text-[#585E72] w-6 tabular-nums">
                    #{idx + 1}
                  </span>
                  <span className="w-2 h-2 rounded-full shrink-0" style={{ background: color }} />
                  <span className="text-xs font-bold text-[#F4F4F6] flex-1 truncate">
                    {u.username}
                  </span>
                  <span className="font-mono text-xs font-bold text-[#9399AD] tabular-nums">
                    {u.count}
                  </span>
                </div>
              );
            })}
            {stats.topUsers.length === 0 && (
              <p className="text-xs text-[#585E72] italic">Belum ada penonton aktif.</p>
            )}
          </div>
        </div>
      </div>
    </div>
  );
}
