/// <reference types="@wdio/globals/types" />
import { browser, $, $$, expect } from '@wdio/globals';

describe('SnapVault Windows 11 Desktop E2E', () => {
  it('muestra la interfaz V2, permite pegar enlaces y navegar por la barra lateral', async () => {
    const title = await browser.getTitle();
    expect(title).toContain('SnapVault');

    // Si aparece el modal legal de primer arranque, aceptarlo
    const legalDialog = await $('[role="dialog"]');
    if (await legalDialog.isExisting()) {
      const acceptBtn = await legalDialog.$('button');
      await acceptBtn.click();
    }

    const textarea = await $('textarea');
    await textarea.setValue('https://x.com/rustlang/status/1858001234567890');
    await expect(textarea).toHaveValue('https://x.com/rustlang/status/1858001234567890');

    // Navegar por la sidebar (Inicio, Descargas, Historial, Guardados, Ajustes)
    const navButtons = await $$('aside nav button');
    expect(navButtons.length).toBe(5);
    await navButtons[2]!.click(); // Historial
    await navButtons[4]!.click(); // Ajustes

    const heading = await $('main h2');
    await expect(heading).toBeDisplayed();
  });
});
