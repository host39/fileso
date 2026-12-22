import "@web/components/Suspense/loading.css";

const FILES = [0, 1, 2];
const FOLDERS = [4, 76];

/** Files move from one folder to the next. */
export function DefaultLoading({ label = "Opening Fileso" }: { label?: string }) {
  return (
    <div role="status" className="app-loading">
      <svg aria-hidden="true" className="app-loading-art" viewBox="0 0 120 80">
        {FILES.map((file) => (
          <g key={file} className="art-file" style={{ animationDelay: `${file * 0.8}s` }}>
            <rect className="art-panel" x={15} y={24} width={18} height={24} rx={3} />
            <path className="art-text" d="M20 32h8M20 38h8" />
          </g>
        ))}
        {FOLDERS.map((x) => (
          <path
            key={x}
            className="art-folder"
            transform={`translate(${x} 38)`}
            d="M0 5a5 5 0 0 1 5-5h9l5 5h16a5 5 0 0 1 5 5v19a5 5 0 0 1-5 5H5a5 5 0 0 1-5-5Z"
          />
        ))}
      </svg>
      {label}
    </div>
  );
}
