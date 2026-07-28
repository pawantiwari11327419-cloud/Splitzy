import './globals.css';
import type { Metadata } from 'next';

export const metadata: Metadata = {
  title: 'Splitzy | Smart Bill Splitting on Stellar',
  description:
    'Splitzy is a Stellar-powered dApp for creating shared bills, recording payments, and settling expenses transparently.',
};

export default function RootLayout({ children }: { children: React.ReactNode }) {
  return (
    <html lang="en">
      <body>{children}</body>
    </html>
  );
}
