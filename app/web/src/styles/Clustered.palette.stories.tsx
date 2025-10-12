import React from 'react';
import { Meta, ColorPalette, ColorItem } from '@storybook/addon-docs/blocks';

<Meta title="Design/Colors" />

<ColorPalette>
  {/* Greyscale */}
  <ColorItem
    title="theme.color.greyscale"
    subtitle="Core neutrals"
    colors={{
      Grey50:  '#FAFDFF',
      Grey100: '#F7F9FB',
      Grey200: '#EEF2F5',
      Grey300: '#E1E6EB',
      Grey400: '#CBD3DA',
      Grey500: '#A9B4BF',
      Grey600: '#7C8692',
      Grey700: '#58606B',
      Grey800: '#3A3E45',
      Grey900: '#1C1E21',
    }}
  />

  {/* Primary (Cyan) */}
  <ColorItem
    title="theme.color.primary"
    subtitle="Cyan scale"
    colors={{
      Cyan50:  '#E6FAFE',
      Cyan100: '#CFF5FB',
      Cyan200: '#A7E8F2',
      Cyan300: '#6FD8E7',
      Cyan400: '#40C8E0',
      Cyan500: '#00BCD4',
      Cyan600: '#00A3B8',
      Cyan700: '#008A9C',
      Cyan800: '#006F80',
      Cyan900: '#005764',
    }}
  />

  {/* Secondary (Orange) */}
  <ColorItem
    title="theme.color.accent"
    subtitle="Orange scale"
    colors={{
      Orange50:  '#FFF3E0',
      Orange100: '#FFE0B2',
      Orange200: '#FFD8A8',
      Orange300: '#FFCC80',
      Orange400: '#FFB74D',
      Orange500: '#FF9800',
      Orange600: '#FB8C00',
      Orange700: '#F57C00',
      Orange800: '#EF6C00',
      Orange900: '#E65100',
    }}
  />

  {/* Support Pastels */}
  <ColorItem
    title="theme.color.support"
    subtitle="Pastel anchors"
    colors={{
      SoftCyanMist: '#A7E8F2',
      WarmPeachTint: '#FFD8A8',
    }}
  />

  {/* Semantics */}
  <ColorItem
    title="theme.color.semantic"
    subtitle="Success / Warning / Danger / Info"
    colors={{
      Success: '#34C759',
      Warning: '#FB8C00',
      Danger:  '#E53935',
      Info:    '#00BCD4',
    }}
  />

  {/* Gradients (preview) */}
  <ColorItem
    title="gradient.primary"
    subtitle="Cyan Mist"
    colors={{ Gradient: 'linear-gradient(135deg,#00BCD4,#A7E8F2)' }}
  />
  <ColorItem
    title="gradient.accent"
    subtitle="Warm Peach"
    colors={{ Gradient: 'linear-gradient(135deg,#FF9800,#FFD8A8)' }}
  />
</ColorPalette>