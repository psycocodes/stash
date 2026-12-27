import type { Metadata, Viewport } from "next";
import "./landing.css";

const title = "stash: the whole internet, one folder";

export const metadata: Metadata = {
  title,
  description: "Share or paste a link from any of more than a hundred sites. stash saves the file on your own device and puts it where it belongs.",
  openGraph: { title },
};

export const viewport: Viewport = { themeColor: "#0B0B0C" };

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
