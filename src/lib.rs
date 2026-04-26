use anchor_lang::prelude::*;

// ID del programa generado por Solana Playground
declare_id!("8qx3H5nojYux5wASHwU2UscQf9tHHyQnHgS8d5CNVVfG");

#[program]
pub mod inventario_electronica {
    use super::*;

    /// Registra un nuevo componente en el inventario.
    /// El numero_parte actua como semilla unica para la direccion de la cuenta.
    pub fn registrar_componente(
        ctx: Context<RegistrarComponente>,
        numero_parte: String,
        categoria: String,
        cantidad: u32,
        precio_unitario: u64,
    ) -> Result<()> {
        let componente = &mut ctx.accounts.componente;
        componente.autoridad = *ctx.accounts.autoridad.key;
        componente.numero_parte = numero_parte;
        componente.categoria = categoria;
        componente.cantidad = cantidad;
        componente.precio_unitario = precio_unitario;
        Ok(())
    }

    /// Actualiza la cantidad disponible (stock) de un componente.
    pub fn actualizar_stock(ctx: Context<ActualizarComponente>, nueva_cantidad: u32) -> Result<()> {
        ctx.accounts.componente.cantidad = nueva_cantidad;
        Ok(())
    }

    /// Actualiza el precio unitario del componente.
    pub fn actualizar_precio(ctx: Context<ActualizarComponente>, nuevo_precio: u64) -> Result<()> {
        ctx.accounts.componente.precio_unitario = nuevo_precio;
        Ok(())
    }

    /// Elimina el componente del inventario y devuelve los lamports a la autoridad.
    pub fn eliminar_componente(_ctx: Context<EliminarComponente>) -> Result<()> {
        // Cierre automatico mediante el atributo 'close'
        Ok(())
    }
}

/// Estructura de datos para un componente electronico.
#[account]
pub struct Componente {
    pub autoridad: Pubkey,    // 32 bytes
    pub numero_parte: String, // Max 32 bytes (ej: "LM317T")
    pub categoria: String,    // Max 32 bytes (ej: "Regulador")
    pub cantidad: u32,        // 4 bytes
    pub precio_unitario: u64, // 8 bytes
}

/// Contexto para la creacion de cuentas basado en el numero de parte.
#[derive(Accounts)]
#[instruction(numero_parte: String)]
pub struct RegistrarComponente<'info> {
    #[account(
        init,
        payer = autoridad,
        // Espacio: discriminador(8) + pubkey(32) + 2 strings(4+32 cada uno) + u32(4) + u64(8)
        space = 8 + 32 + (4 + 32) * 2 + 4 + 8,
        // Semillas: prefijo constante + wallet del usuario + nombre del componente.
        seeds = [b"inventario", autoridad.key().as_ref(), numero_parte.as_bytes()],
        bump
    )]
    pub componente: Account<'info, Componente>,

    #[account(mut)]
    pub autoridad: Signer<'info>,

    pub system_program: Program<'info, System>,
}

/// Contexto optimizado para modificaciones de datos.
#[derive(Accounts)]
pub struct ActualizarComponente<'info> {
    #[account(mut, has_one = autoridad)]
    pub componente: Account<'info, Componente>,
    pub autoridad: Signer<'info>,
}

/// Contexto para la eliminacion de registros.
#[derive(Accounts)]
pub struct EliminarComponente<'info> {
    #[account(mut, close = autoridad, has_one = autoridad)]
    pub componente: Account<'info, Componente>,
    pub autoridad: Signer<'info>,
}