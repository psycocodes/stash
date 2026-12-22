import type { Metadata } from "next";

export const metadata: Metadata = {
  title: "stash",
  description: "Save videos, music and pictures from a link.",
};

export default function RootLayout({ children }: LayoutProps<"/">) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
