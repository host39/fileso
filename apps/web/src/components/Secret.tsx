import Button from "@web/components/Button/Button";
import { type FC, useState } from "react";

/** Text to use somewhere else, with a button that copies it. */
export const Secret: FC<{ label: string; text: string }> = ({ label, text }) => {
  const [isCopied, setCopied] = useState(false);
  const copy = async () => {
    await navigator.clipboard.writeText(text);
    setCopied(true);
  };
  return (
    <div className="mb-3">
      <div className="mb-1 flex items-end justify-between">
        <span className="field-label mb-0">{label}</span>
        {/* Browsers offer the clipboard only over HTTPS and on localhost. */}
        {navigator.clipboard && (
          <Button icon={isCopied ? "check" : "copy"} onClick={copy}>
            {isCopied ? "Copied" : "Copy"}
          </Button>
        )}
      </div>
      <pre className="code-line select-all">{text}</pre>
    </div>
  );
};
