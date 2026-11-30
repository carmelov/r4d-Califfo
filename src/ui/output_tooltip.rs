use crate::models::Geometria;

pub fn output_tab_tooltip(row: usize, col: usize, gf: &Geometria, ffvesic: bool, m_ec7: bool, prof_bh: bool) -> &'static str {
    let teoria = gf.teoria;
    let drenata = gf.drenata;
    let sq_fond = (gf.Lfond - gf.Bfond).abs() < 1e-5;

    match (row, col) {
        (0, 0) => if !drenata {
            match teoria { 6 => "Nc=5·tan(π/4+φ'/2)^4", _ => "Nc=(Nq-1)/tan(φ')" }
        } else {
            match teoria { 0 => "Nc=1.5·π+1", 5 => "Nc=6.0", 6 => "Nc=1.0", _ => "Nc=π+2" }
        },
        (0, 1) => match teoria {
            0 => "Nq=exp(2·(0.75·π-φ'/2)·tan(φ'))/(2·cos²(π/4+φ'/2))",
            5 => "Nq=Kp/Ka",
            6 => "Nq=tan(π/4+φ'/2)^6",
            _ => "Nq=exp(π·tan(φ'))·Kp(φ')\nKp=coefficiente di spinta passiva",
        },
        (0, 2) => if teoria == 6 { "Ny=Nq+1" } else {
            match gf.ennegamma {
                0 => match teoria {
                    0 | 14 => "Vedi funzione Ny di Terzaghi in Strumenti",
                    1 | 16 => "Ny=(Nq-1)·tan(1.4·φ')",
                    2 | 17 => "Ny=1.5·(Nq-1)·tan(φ')",
                    3 | 18 => "Ny=2·(Nq+1)·tan(φ')",
                    4 | 15 => "Ny=1.8·(Nq-1)·tan(φ')",
                    7 => "Ny=(Nq-0.6)·tan(1.33·φ')",
                    _ => "Ny=2·(Nq-1)·tan(φ')",
                },
                1 => "ny=2·(Nq+1)·tan(φ')·tan(π/4+0.2·φ')",
                2 => "ny=tan(φ')·exp(0.66+5.11·tan(φ'))",
                3 => "ny=(tan(φ'))^(2·π/5)·exp((π+3·π²·tan(φ'))/6)",
                4 => "ny=(Nq-0.6)·tan(1.33·φ')",
                5 => "ny=0.1045·exp(9.6·φ')",
                6 => "ny=1.1·(Nq-1)·tan(1.3·φ')",
                7 => "ny=0.01·exp(0.25·φ')  (φ' in deg)",
                8 => "ny=6·φ'/(40-φ')  (φ' in deg)",
                9 => "ny=exp(-1.646+0.173·φ')  (φ' in deg)",
                10 => "ny=exp(-2.046+0.173·φ')  (φ' in deg)",
                11 => "ny=(2·Nq+1)·tan(φ')^1.35",
                12 => "ny=(2·Nq+1)·tan(1.07·φ')",
                13 => "ny=(2·Nq+1)·tan(φ')^1.45",
                14 => "Vedi funzione Ny di Terzaghi in Strumenti",
                15 => "ny=1.8·(Nq-1)·tan(φ')",
                16 => "ny=(Nq-1)·tan(1.4·φ')",
                17 => "ny=1.5·(Nq-1)·tan(φ')",
                18 => "ny=2.0·(Nq+1)·tan(φ')",
                _ => "ny=2.0·(Nq-1)·tan(φ')",
            }
        },
        (1, 0) => match teoria {
            0 => if sq_fond { "sc=1.3" } else { "sc=1.0" },
            1 => "sc=1.0+0.2·Kp(φ')·B'/L'  (B'<L')",
            2 => if drenata { "sc=0.2·B'/L'" } else { "sc=1+(Nq/Nc)·(B'/L')" },
            3 => if drenata { if !ffvesic { "sc=1+0.2·B'/L'" } else { "sc=1+0.2·B/L" } }
                 else if !ffvesic { "sc=1+Nq·B'/(Nc·L')" } else { "sc=1+Nq·B/(Nc·L)" },
            4 => if drenata { "sc=1+0.2·B'/L'" } else { "sc=1+0.2·Kp(φ')·B'/L'" },
            5 => "sc=1.0",
            6 => "sc=sq-(1-sq)/(Nq-1)",
            7 => if drenata { "sc=1+c1·B'/L'+c2·radq(D/B)" } else { "sc=sq-(1-sq)/(Nq-1)" },
            8 => if drenata { "sc=1+0.2·B'/L'" } else { "sc=1+(B'/L')·(Nq/Nc)" },
            9 => if drenata { if sq_fond { "sc=1.2" } else { "sc=1+0.2·B'/L'" } } else { "sc=(sq·Nq-1)/(Nq-1)" },
            _ => "",
        },
        (1, 1) => match teoria {
            0 | 5 => "sq=1.0",
            1 | 4 => if drenata { "sq=1.0" } else { "sq=1+0.1·B'·Kp(φ')/L'" },
            2 => if drenata { "sq=1.0" } else { "sq=1+iq·B'·sin(φ')/L'" },
            3 => if drenata { "sq=1.0" } else if !ffvesic { "sq=1+B'·tan(φ')/L'" } else { "sq=1+B·tan(φ')/L" },
            6 => "sq=1+(B'/L')·sin(φ')",
            7 => if drenata { "sq=1.0" } else { "sq=1+(0.098·φ'-1.64)·(D/B)^(0.7-0.01·φ')·(B'/L')^(1-0.16·D/B)" },
            8 => if drenata { "sq=1.0" } else { "sq=1+(B'/L')·tan(φ')" },
            9 => if drenata { "sq=1.0" } else if !sq_fond { "sq=1+B'·sin(φ')/L'" } else { "sq=1+sin(φ')" },
            _ => "",
        },
        (1, 2) => match teoria {
            0 => if sq_fond { "sy=1.3" } else { "sy=1.0" },
            1 => if drenata { "sy=1.0" } else { "sy=1+0.1·B'·Kp(φ')/L'" },
            2 => if drenata { "sy=0.0" } else { "sy=1-0.4·iy·B'/L'" },
            3 => if drenata { "sy=0.0" } else if !ffvesic { "sy=1-0.4·B'/L'" } else { "sy=1-0.4·B/L" },
            4 => if drenata { "sy=0.0" } else { "sy=1+0.1·B'·Kp(φ')/L'" },
            5 => "sy=1.0",
            6 => "sy=1-0.4·B'/L'",
            7 => if drenata { "sy=0.0" } else { "sy=1+(0.0336·φ'-1)·B'/L'" },
            8 => if drenata { "sy=0.0" } else { "sy=1-0.3·(B'/L')" },
            9 => if drenata { "sy=0.0" } else if !sq_fond { "sy=1-0.3·B'/L'" } else { "sy=0.7" },
            _ => "",
        },
        (2, 0) => match teoria {
            0 | 5 | 8 | 9 => "dc=1.0",
            1 => if drenata { "dc=1+0.2·D/B" } else { "dc=1+0.2·D·radq(Kp(φ'))/B" },
            2 => if drenata { if !prof_bh { "dc=0.4·K (con D/B')" } else { "dc=0.4·K (con D/B)" } } else { "dc=dq-(1-dq)/(Nq-1)" },
            3 | 6 => if drenata && teoria == 3 { "dc=1+0.4·K" } else { "dc=dq-(1-dq)/(Nq-1)" },
            4 => if drenata { "dc=1+0.4·K" } else { "dc=dq-(1-dq)/(Nc·tan(φ'))" },
            7 => if drenata { "dc=1+0.27·radq(D/B)" } else { "dc=dq-(1-dq)/(Nq-1)" },
            _ => "",
        },
        (2, 1) => match teoria {
            0 | 5 | 8 | 9 => "dq=1.0",
            1 => if drenata { "dq=1.0" } else { "dq=1+0.1·D·radq(Kp)/B" },
            2 | 3 | 4 | 6 => if drenata { "dq=1.0" } else { "dq=1+2·K·(1-sin(φ'))²·tan(φ')" },
            7 => if drenata { "dq=1.0" } else { "dq=1+(0.0036·φ'+0.393)·(D/B')^-0.27" },
            _ => "",
        },
        (2, 2) => match teoria {
            1 => if drenata { "dy=1.0" } else { "dy=1+0.1·D·radq(Kp)/B" },
            8 => if drenata { "dy=0.0" } else { "dy=1.0" },
            _ => "dy=1.0",
        },
        (3, 0) => match teoria {
            0 | 5 => "ic=1.0",
            1 => "ic=(1-θ/90)²  (θ=atan(V/N))",
            2 => if drenata { "ic=0.5-0.5·radq(1-Vy/(B'·L'·cu))" } else { "ic=iq-(1-iq)/(Nq-1)" },
            3 => if drenata { "ic=1-m·H/(B'·L'·cu·Nc)" } else { "ic=iq-(1-iq)/(Nq-1)" },
            4 => if drenata { "ic=1-m·V/(B'·L'·cu·Nc)" } else { "ic=iq-(1-iq)/(Nq-1)" },
            6 => "ic=iq-(1-iq)/(Nq-1)",
            7 => if drenata { "ic=1-1.1·m·H/(B'·L'·cu·Nc)" } else { "ic=iq-(1-iq)/(Nq-1)" },
            8 => if drenata { "ic=0.5·(1+radq(1-H/(B'·L'·cu)))" } else { "ic=(iq·Nq-1)/(Nq-1)" },
            9 => if drenata { "ic=0.5+0.5·radq(1-V/(B'·L'·cu))" } else { "ic=(iq·Nq-1)/(Nq-1)" },
            _ => "",
        },
        (3, 1) => match teoria {
            0 | 5 => "iq=1.0",
            1 => "iq=(1-θ/90)²",
            2 => if drenata { "iq=1.0" } else { "iq=(1-0.5·Vy/(N+B'·L'·c'/tan(φ')))^5" },
            3 | 4 | 6 => if drenata { "iq=1.0" } else { "iq=(1-V/(N+B'·L'·c'/tan(φ')))^m" },
            7 => if drenata { "iq=1.0" } else { "iq=(1-V/(N+B'·L'·c'/tan(φ')))^(m+1)" },
            8 => if drenata { "iq=1.0" } else { "iq=iqB·(1-θ/90)+iqL·θ/90" },
            9 => if drenata { "iq=1.0" } else if !m_ec7 { "iq=(1-V/(N+B'·L'·c'/tan(φ')))^m (m con B', L')" } else { "iq=(1-V/(N+B'·L'·c'/tan(φ')))^m (m con B, L)" },
            _ => "",
        },
        (3, 2) => match teoria {
            0 => "iy=1.0",
            1 => if drenata { "iy=0.0" } else { "iy=(1-θ/φ')²" },
            2 => if drenata { "iy=0.0" } else { "iy=(1-(0.7-η/450)·Vy/(N+B'·L'·c'/tan(φ')))^5" },
            3 | 4 | 6 | 9 => if drenata { "iy=0.0" } else { "iy=(1-V/(N+B'·L'·c'/tan(φ')))^(m+1)" },
            5 => if drenata { "iy=0.0" } else { "iy=1.0" },
            7 => if drenata { "iy=0.0" } else { "iy=(1-V/(N+B'·L'·c'/tan(φ')))^(m+2)" },
            8 => if drenata { "iy=0.0" } else { "iy=iyB·(1-θ/90)+iyL·θ/90" },
            _ => "",
        },
        (4, 0) => match teoria {
            2 | 3 | 7 => if drenata { "bc=1-2·α/(π+2)" } else { "bc=bq-(1-bq)/(Nq-1)" },
            4 | 9 => if drenata { "bc=1-2·α/(π+2)" } else { "bc=bq-(1-bq)/(Nc·tan(φ'))" },
            6 => "bc=bq-(1-bq)/(Nq-1)",
            _ => "bc=1.0",
        },
        (4, 1) => match teoria {
            2 => if drenata { "bq=1.0" } else { "bq=exp(-2·α·tan(φ'))" },
            3 | 4 | 6 | 7 | 9 => if drenata { "bq=1.0" } else { "bq=(1-α·tan(φ'))²" },
            _ => "bq=1.0",
        },
        (4, 2) => match teoria {
            2 => if drenata { "by=0.0" } else { "by=exp(-2.7·α·tan(φ'))" },
            3 | 6 | 7 | 9 => if drenata { "by=0.0" } else { "by=(1-α·tan(φ'))²" },
            4 => if drenata { "by=0.0" } else { "by=bq-(1-bq)/(Nc·tan(φ'))" },
            _ => "by=1.0",
        },
        (5, 0) => match teoria {
            2 => if drenata { "gc=2·β/(π+2)" } else { "gc=gq-(1-gq)/(Nq-1)" },
            3 | 7 => if drenata { "gc=1-2·β/(π+2)" } else { "gc=gq-(1-gq)/(Nq-1)" },
            4 => if drenata { "gc=1-2·β/(π+2)" } else { "gc=gq-(1-gq)/(Nc·tan(φ'))" },
            6 => "gc=gq-(1-gq)/(Nq-1)",
            _ => "gc=1.0",
        },
        (5, 1) => match teoria {
            2 => if drenata { "gq=1.0" } else { "gq=(1-0.5·tan(β))^5" },
            3 | 4 | 6 | 7 => if drenata { "gq=1.0" } else { "gq=(1-tan(β))²" },
            _ => "gq=1.0",
        },
        (5, 2) => match teoria {
            2 => if drenata { "gy=0.0" } else { "gy=(1-0.5·tan(β))^5" },
            3 | 4 | 6 | 7 => if drenata { "gy=0.0" } else { "gy=(1-tan(β))²" },
            _ => "gy=1.0",
        },
        (6, 0) => if !gf.punz { "pc=1.0" } else if drenata { "pc=1.0 (NON drenata)" } else {
            match gf.critpunz {
                0 => "pc=2·Nc(φ'_rid)/(3·Nc(φ'))",
                2 => "Se Ir<Ir_crit: pc=pq-(1-pq)/(Nc·tan(φ'))\nAltrimenti: pc=1.0",
                _ => "pc=1.0",
            }
        },
        (6, 1) => if !gf.punz { "pq=1.0" } else if drenata { "pq=1.0 (NON drenata)" } else {
            match gf.critpunz {
                0 => "pq=Nq(φ'_rid)/Nq(φ')",
                1 => "pq=Nq(φ'_rid)/Nq(φ') (se dr>2/3 pq=1.0)",
                2 => "pq=exp(α) (se Ir>Ir_crit pq=1.0)",
                _ => "pq=1.0",
            }
        },
        (6, 2) => if !gf.punz { "py=1.0" } else if drenata { "py=1.0 (NON drenata)" } else {
            match gf.critpunz {
                0 => "py=Ny(φ'_rid)/Ny(φ')",
                1 => "py=Ny(φ'_rid)/Ny(φ') (se dr>2/3 py=1.0)",
                2 => "py=exp(α) (se Ir>Ir_crit py=1.0)",
                _ => "py=1.0",
            }
        },
        (7, 0) => if gf.sisma == 0 { "ec=1.0" } else if gf.sisma == 1 {
            if gf.trsisma == 3 { "ec=1-0.36·khk" } else { "ec=1.0" }
        } else {
            match gf.trsisma {
                1 => "ec=D·khi²+E·khi+1",
                2 => "ec=(1-V/(0.85·N))³·(1-M/(0.5·N·B))^1.8·(1-khi/tan(φ'))^0.35",
                3 => "ec=exp(-4.3·khi^(1+d))",
                5 => "ec=(KPE/KAE-1)/(KP/KA-1)",
                _ => "ec=1.0",
            }
        },
        (7, 1) => if gf.sisma == 0 { "eq=1.0" } else if gf.sisma == 1 {
            match gf.trsisma { 1 => "eq=1-0.4·khk", 2 => "eq=(1-khk/tan(φ'))^0.35", 3 => "eq=1-0.85·khk", 4 => "eq=1-khk/tan(φ')", _ => "eq=1.0" }
        } else {
            match gf.trsisma {
                1 => "eq=B·khi²+C·khi+1",
                2 => "eq=(1-V/(0.85·N))³·(1-M/(0.5·N·B))^1.8·(1-khi/tan(φ'))^0.35",
                3 => "eq=(1-kv)·exp(-5.3·khi^1.2)",
                4 => "eq=(1-kv)·(1-khi/tan(φ'))^2.5",
                5 => "eq=KAE/KP",
                _ => "eq=1.0",
            }
        },
        (7, 2) => if gf.sisma == 0 { "ey=1.0" } else if gf.sisma == 1 {
            match gf.trsisma { 1 => "ey=1-1.3·khk", 2 => "ey=(1-khk/tan(φ'))^0.45", 3 => "ey=1-1.2·khk", 4 => "ey=(1-khk/tan(φ'))²", _ => "ey=1.0" }
        } else {
            match gf.trsisma {
                1 => "ey=A·khi²+F·khi+1",
                2 => "ey=(1-V/(0.85·N))³·(1-M/(0.5·N·B))^1.8·(1-khi/tan(φ'))^0.35",
                3 => "ey=(1-kv)·exp(-9·khi^1.1)",
                4 => "ey=(1-kv)·(1-khi/tan(φ'))^3.5",
                5 => "ey=(NgammaE/Ngamma)·(1-kv)",
                _ => "ey=1.0",
            }
        },
        _ => "",
    }
}
