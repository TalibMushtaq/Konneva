import type { Metadata } from "next";
import { SiteFooter } from "@/components/SiteFooter";
import { SiteHeader } from "@/components/SiteHeader";
import { LinuxGuide } from "@/components/guides/LinuxGuide";

export const metadata: Metadata = {
  title: "Konneva for Omarchy / Arch — install guide",
  description:
    "Download the Konneva package for Omarchy 4 and Arch, verify it, install with pacman and enable autostart.",
};

export default function LinuxPage() {
  return (
    <div className="page">
      <SiteHeader />
      <main className="guide">
        <LinuxGuide />
      </main>
      <SiteFooter />
    </div>
  );
}
