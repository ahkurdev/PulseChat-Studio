import { describe, it, expect, beforeEach } from 'vitest';
import { render, screen, fireEvent, waitFor } from '@testing-library/react';
import { ChatMessageCard } from '@/components/ChatMessageCard';
import { PulseChatLogo } from '@/components/PulseChatLogo';
import { SplashScreen } from '@/components/SplashScreen';
import { DashboardApp } from '@/windows/dashboard/DashboardApp';
import { useStudioStore } from '@/store/studioStore';
import { ChatMessage, DEFAULT_SETTINGS, OVERLAY_THEMES, safeHttpsUrl } from '@/types/chat';

function makeSampleMessage(overrides: Partial<ChatMessage> = {}): ChatMessage {
  return {
    id: 'msg-1',
    platform: 'tiktok',
    username: 'TesterUser',
    avatar: '',
    message: 'Halo studio!',
    timestamp: Date.now(),
    badges: [],
    color: '#FE2C55',
    isModerator: false,
    isSubscriber: true,
    isVerified: false,
    isBroadcaster: false,
    eventType: 'chat',
    emotes: [],
    ...overrides,
  };
}

describe('PulseChat Studio Security, Themes & Animations', () => {
  beforeEach(() => {
    useStudioStore.setState({
      messages: [],
      pinnedMessage: null,
      settings: { ...DEFAULT_SETTINGS },
      activeView: 'command',
      commandPaletteOpen: false,
    });
  });

  it('rejects javascript: and http: avatar URLs while allowing https:', () => {
    expect(safeHttpsUrl('javascript:alert(1)')).toBe('');
    expect(safeHttpsUrl('http://insecure.local/a.png')).toBe('');
    expect(safeHttpsUrl('https://cdn.example.com/avatar.png')).toBe(
      'https://cdn.example.com/avatar.png',
    );
  });

  it('renders XSS probe payloads safely as text without executing or injecting DOM tags', () => {
    const xssMsg = makeSampleMessage({
      username: '<img src=x onerror=alert(1)>',
      avatar: 'javascript:alert(1)',
      message: '<script>alert("xss")</script>',
      eventType: 'gift',
      extra: { giftName: '<svg onload=alert(1)>', giftCount: 1, diamondCount: 50 },
    });

    const { container } = render(
      <ChatMessageCard msg={xssMsg} settings={DEFAULT_SETTINGS} />,
    );

    expect(container.querySelector('script')).toBeNull();
    expect(container.querySelector('svg[onload]')).toBeNull();
    expect(container.querySelector('img[src^="javascript:"]')).toBeNull();
    expect(screen.getByText('<img src=x onerror=alert(1)>')).toBeInTheDocument();
    expect(screen.getByText('<script>alert("xss")</script>')).toBeInTheDocument();
  });

  it('renders all 15 studio overlay themes cleanly', () => {
    expect(OVERLAY_THEMES).toHaveLength(15);
    for (const theme of OVERLAY_THEMES) {
      const { unmount } = render(
        <ChatMessageCard
          msg={makeSampleMessage({ id: `m-${theme.id}`, message: `Theme ${theme.id}` })}
          settings={{ ...DEFAULT_SETTINGS, overlayTheme: theme.id }}
        />,
      );
      expect(screen.getByText(`Theme ${theme.id}`)).toBeInTheDocument();
      unmount();
    }
  });

  it('applies directional side-slide animation classes based on chatAlign', () => {
    const { container: leftContainer } = render(
      <ChatMessageCard
        msg={makeSampleMessage({ id: 'left-1' })}
        settings={{ ...DEFAULT_SETTINGS, chatAlign: 'bottom-left' }}
      />,
    );
    expect(leftContainer.firstElementChild).toHaveClass('animate-chat-left');

    const { container: rightContainer } = render(
      <ChatMessageCard
        msg={makeSampleMessage({ id: 'right-1' })}
        settings={{ ...DEFAULT_SETTINGS, chatAlign: 'top-right' }}
      />,
    );
    expect(rightContainer.firstElementChild).toHaveClass('animate-chat-right');
  });

  it('handles clearMessages and pinMessage core events in store', () => {
    const store = useStudioStore.getState();
    const msg = makeSampleMessage({ id: 'ev-1', message: 'Keep going!' });
    store.applyCoreEvent({ kind: 'chatMessage', payload: msg });
    expect(useStudioStore.getState().messages).toHaveLength(1);

    store.applyCoreEvent({
      kind: 'pinMessage',
      payload: { message: msg, durationSecs: 10 },
    });
    expect(useStudioStore.getState().pinnedMessage?.message.id).toBe('ev-1');

    store.applyCoreEvent({ kind: 'clearMessages' });
    expect(useStudioStore.getState().messages).toHaveLength(0);
    expect(useStudioStore.getState().pinnedMessage).toBeNull();
  });

  it('deduplicates chatMessage events with identical ids', () => {
    const store = useStudioStore.getState();
    const dup = makeSampleMessage({ id: 'dup-1', message: 'No double post!' });
    store.applyCoreEvent({ kind: 'chatMessage', payload: dup });
    store.applyCoreEvent({ kind: 'chatMessage', payload: dup });
    expect(useStudioStore.getState().messages).toHaveLength(1);
  });

  it('renders PulseChatLogo mark SVG with pulse waveform', () => {
    const { container } = render(<PulseChatLogo size={64} animated />);
    const svg = container.querySelector('svg');
    expect(svg).toBeInTheDocument();
    expect(svg).toHaveAttribute('width', '64');
    expect(svg?.querySelector('polyline.pulsechat-logo-wave')).not.toBeNull();
  });

  it('shows startup splash screen with author ahkurdev and skips on click', async () => {
    render(<DashboardApp />);
    expect(screen.getByTestId('splash-screen')).toBeInTheDocument();
    expect(screen.getByTestId('splash-author')).toHaveTextContent('ahkurdev');

    fireEvent.click(screen.getByRole('button', { name: 'Skip Intro' }));
    await waitFor(
      () => expect(screen.queryByTestId('splash-screen')).not.toBeInTheDocument(),
      { timeout: 1500 },
    );
  });

  it('renders SplashScreen directly and calls onComplete when ready', async () => {
    let completed = false;
    render(<SplashScreen ready={true} onComplete={() => { completed = true; }} />);
    expect(screen.getByText('ahkurdev')).toBeInTheDocument();
    fireEvent.keyDown(window, { key: 'Escape' });
    await waitFor(() => expect(completed).toBe(true), { timeout: 1500 });
  });

  it('renders DashboardApp and opens Command Palette with Ctrl+K', async () => {
    render(<DashboardApp />);
    await waitFor(() => expect(useStudioStore.getState().initialized).toBe(true));
    expect(screen.getByText('PulseChat Studio')).toBeInTheDocument();

    fireEvent.keyDown(window, { key: 'k', ctrlKey: true });
    expect(
      await screen.findByPlaceholderText('Type a command, theme, or view…'),
    ).toBeInTheDocument();
  });
});
