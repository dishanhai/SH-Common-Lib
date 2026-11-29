// Author: dishanhai
package com.dishanhai.sh_common_lib.mixin.jei_ae2;

import appeng.api.stacks.AEKey;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Pseudo;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.ModifyVariable;

@Pseudo
@Mixin(targets = "appeng.api.stacks.VariantCounter", remap = false)
abstract class Ae2VariantCounterMixin {
    @Shadow public abstract long get(AEKey key);

    // AE2 uses this addition for both individual stacks and bulk counter merges.
    @ModifyVariable(method = "add(Lappeng/api/stacks/AEKey;J)V", at = @At("HEAD"), argsOnly = true, ordinal = 0, require = 1)
    private long shclib$clampPositiveAddition(long amount, AEKey key) {
        if (amount <= 0) return amount;
        long current = get(key);
        return current > 0 ? Math.min(amount, Long.MAX_VALUE - current) : amount;
    }
}
