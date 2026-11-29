import { beforeEach, describe, expect, it } from 'vitest';
import { setScreenScale } from '../../tools/testing/mason-test-kit/ns-layout';
import { styleKey } from '../../tools/testing/mason-test-kit/style-keys';
import { masonHost } from '../../tools/testing/mason-test-kit/style-hosts';
import { setCssUnitContext } from './units';
import { beginStyleWrite, cssLengthToDip, endStyleWrite, isSideList, refreshViewportUnits, resolveGridTrackUnits } from './style';
import './properties';

describe('repro: dynamic/small/large viewport units (dvh, svh, lvh, dvw, svw, lvw)', () => {
  beforeEach(() => {
    setScreenScale(2);
    setCssUnitContext({ rootFontSize: 16, viewportWidth: 400, viewportHeight: 800 });
  });

  it('control: classic vh/vw work across calc(), grid tracks, gap/inset properties, side lists, and resize tracking', () => {
    expect(cssLengthToDip('calc(100vh - 40px)')).toBe(760);
    expect(resolveGridTrackUnits('100vh 50vw')).toBe('800px 200px');
    expect(isSideList('5vh 2vw')).toBe(true);

    const { under, style } = masonHost();
    (style as any)['row-gap'] = '10vh';
    (style as any)['top'] = '5vh';
    expect(under.getFloat32(styleKey('GAP_ROW_VALUE'))).toBeCloseTo(80 * 2, 3);
    expect(under.getFloat32(styleKey('INSET_TOP_VALUE'))).toBeCloseTo(40 * 2, 3);

    let reapplied = 0;
    const target: Record<string, unknown> = {
      set customProp(_v: unknown) {
        reapplied++;
      },
    };
    beginStyleWrite(target, 'customProp', '85vh');
    endStyleWrite();
    refreshViewportUnits();
    expect(reapplied).toBe(1);
  });

  it.fails('calc(100dvh - 40px) and min(85dvh, 600px) fail because unitToCssPx only handles vw/vh/vmin/vmax', () => {
    expect(cssLengthToDip('calc(100dvh - 40px)')).toBe(760);
    expect(cssLengthToDip('min(85dvh, 600px)')).toBe(600);
  });

  it.fails('grid tracks with dvh/dvw are not expanded by GRID_RELATIVE_LENGTH', () => {
    expect(resolveGridTrackUnits('100dvh 50dvw')).toBe('800px 200px');
  });

  it.fails('shorthand side lists reject dvh/svh/lvh/dvw because SIDE_TOKEN only lists vw/vh/vmin/vmax', () => {
    expect(isSideList('5dvh 2dvw')).toBe(true);
    expect(isSideList('10svh 4lvw')).toBe(true);
  });

  it.fails('gap and inset CSS properties drop or misparse dvh/svh/lvh because UNITS_CORE_MISREADS omits them', () => {
    const { under, style } = masonHost();
    (style as any)['row-gap'] = '10dvh';
    (style as any)['top'] = '5svh';
    expect(under.getFloat32(styleKey('GAP_ROW_VALUE'))).toBeCloseTo(80 * 2, 3);
    expect(under.getFloat32(styleKey('INSET_TOP_VALUE'))).toBeCloseTo(40 * 2, 3);
  });

  it.fails('beginStyleWrite() does not track dvh/svh/lvh for refreshViewportUnits() because VIEWPORT_UNIT_TEXT misses them', () => {
    let reapplied = 0;
    const target: Record<string, unknown> = {
      set customProp(_v: unknown) {
        reapplied++;
      },
    };
    beginStyleWrite(target, 'customProp', '85dvh');
    endStyleWrite();
    refreshViewportUnits();
    expect(reapplied).toBe(1);
  });
});
