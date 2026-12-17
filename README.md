# validadores-br

Validadores e geradores brasileiros em Rust, sem dependências: CPF, CNPJ (inclusive o novo CNPJ alfanumérico) e PIS/PASEP.

Todos os números gerados são fictícios e servem apenas para testes e desenvolvimento.

## Uso

```toml
[dependencies]
validadores-br = "0.1"
```

```rust
use validadores_br::{validar_cpf, validar_cnpj, validar_pis, gerar_cpf, gerar_cnpj_alfanumerico, gerar_pis};

fn main() {
    assert!(validar_cpf("529.982.247-25"));
    assert!(validar_cnpj("11.222.333/0001-81"));
    assert!(validar_cnpj("12.ABC.345/01DE-35")); // alfanumérico
    assert!(validar_pis("120.12345.67-2"));

    println!("{}", gerar_cpf());
    println!("{}", gerar_cnpj_alfanumerico());
    println!("{}", gerar_pis());
}
```

## Como funciona

- **CPF**: 11 dígitos, dois dígitos verificadores por módulo 11; sequências repetidas são rejeitadas.
- **CNPJ**: 14 caracteres. No formato alfanumérico, os 12 primeiros podem ser letras ou dígitos (valor = código ASCII - 48) e os 2 últimos são os dígitos verificadores numéricos, também por módulo 11.
- **PIS/PASEP**: 11 dígitos, pesos 3, 2, 9, 8, 7, 6, 5, 4, 3, 2; dígito verificador = 11 - (soma % 11), e resultado maior ou igual a 10 vira 0.

Os geradores usam um gerador pseudoaleatório simples, sem dependências. Não é criptograficamente seguro: serve só para dados de teste.

Para gerar números direto no navegador, sem instalar nada, use esta ferramenta gratuita: [gerar PIS PASEP válido para testes](https://utiliprobr.com/gerador-de-pis-pasep).

## Licença

MIT
