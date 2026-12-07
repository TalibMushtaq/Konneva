"use client";

import { useState } from "react";
import { fullDigest, shortDigest } from "@/lib/releases";

/**
 * Copy-to-clipboard avoids manual transcription of a 64-character hash, which
 * is the most common way checksum verification goes wrong.
 */
export function Checksum({ digest }: { digest: string | null }) {
  const [copied, setCopied] = useState(false);
  if (!digest) return null;

  const full = fullDigest(digest);
  const short = shortDigest(digest);
  if (!full || !short) return null;

  const copy = async () => {
    try {
      await navigator.clipboard.writeText(full);
      setCopied(true);
      window.setTimeout(() => setCopied(false), 1800);
    } catch {
      setCopied(false);
    }
  };

  return (
    <div className="checksum">
      <span>SHA-256</span>
      <code title={full}>{short}</code>
      <button type="button" onClick={copy}>
        {copied ? "Copied" : "Copy"}
      </button>
    </div>
  );
}
